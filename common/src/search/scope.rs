use super::*;
pub(super) fn allowed(p: &str, drives: &str) -> bool {
    let b = p.as_bytes();
    b.len() > 3
        && b[0].is_ascii_alphabetic()
        && drives.contains((b[0] as char).to_ascii_uppercase())
        && &b[1..3] == b":\\"
        && !p[3..].contains([':', '/', '\n', '\r'])
        && !p[3..].split('\\').any(|s| matches!(s, "." | ".." | ""))
}

/// The first line used to select an engine. Keep the second line even for older preferences.
fn parse(text: &str) -> String {
    let drives = text.lines().nth(1).unwrap_or("*");
    if drives == "*" {
        return drives.into();
    }
    drives.chars().filter(char::is_ascii_alphabetic).collect::<String>().to_ascii_uppercase()
}

pub(super) fn settings() -> String {
    let text = exclude_file()
        .and_then(|p| fs::read_to_string(p.with_file_name("search-scope.txt")).ok())
        .unwrap_or_default();
    parse(&text)
}

fn scope_from(path: &std::path::Path) -> Option<String> {
    crate::style::read_or_missing(path).ok().map(|text| parse(&text))
}

/// A missing scope means all drives. A read failure must not broaden a request for an index.
pub fn index_scope() -> Option<String> {
    scope_from(&exclude_file()?.with_file_name("search-scope.txt"))
}

pub(super) fn selection(drives: &[char], selected: &str, rules: &[Exclude]) -> String {
    drives.iter().copied()
        .filter(|d| (selected == "*" || selected.contains(*d)) && !rules.iter().any(|r| r.hides_drive(*d)))
        .collect()
}

/// Exclude deleted entries before the service caps results, so they cannot displace live matches.
pub(super) fn indexed_rules(mut rules: Vec<Exclude>) -> Vec<Exclude> {
    rules.extend(parse_excludes(r"\$Recycle.Bin"));
    rules
}

/// Explorer must not fall back to walking all drives when the user selected just a subset.
pub fn search_drives(q: &str, requested: &[char]) -> Option<(Vec<String>, String)> {
    let rules = excludes();
    let mounted = drive_letters();
    let candidates: Vec<_> = mounted.into_iter().filter(|d| requested.contains(d)).collect();
    let selected = selection(&candidates, &settings(), &rules);
    let restricted = selected.len() < candidates.len() || !rules.is_empty();
    lookup(q, &selected, &indexed_rules(rules)).or_else(|| restricted.then(Default::default))
}

pub(super) fn lookup(q: &str, drives: &str, rules: &[Exclude]) -> Option<(Vec<String>, String)> {
    if drives.is_empty() || q.trim().is_empty() || q.len() > REQUEST_MAX || q.chars().any(char::is_control) {
        return Some(Default::default());
    }
    let replies = drive_replies(&drives.chars().collect::<Vec<_>>(), |d| ask_excluding(d, q, rules)?.ok());
    merge(replies, drives)
}

fn merge(replies: Vec<String>, drives: &str) -> Option<(Vec<String>, String)> {
    if replies.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    let mut more = String::new();
    for reply in replies {
        for p in reply.lines() {
            if let Some(extra) = p.strip_prefix("... ") {
                more = extra.into();
            } else if allowed(p, drives) && !p.split('\\').any(|c| c.eq_ignore_ascii_case("$Recycle.Bin")) {
                out.push(p.to_owned());
            }
        }
    }
    Some((out, more))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_scope_never_broadens_an_unreadable_selection() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(scope_from(&dir.join("missing-search-scope.txt")).as_deref(), Some("*"));
        assert_eq!(scope_from(dir), None);
    }

    #[test]
    fn legacy_everything_is_native() {
        assert_eq!(parse("everything\nce"), parse("native\nce"));
        assert_eq!(parse("native\r\nce"), "CE");
        assert_eq!(parse("auto\nD"), "D");
        assert_eq!(parse("native\n*"), "*");
        assert_eq!(parse(""), "*");
    }

    #[test]
    fn selection_matches_scope_and_whole_drive_exclusions() {
        let rules = parse_excludes("D:\nC:\\build");
        assert_eq!(selection(&['C','D','E'], "DECX", &rules), "CE");
        assert_eq!(selection(&['C','D','E'], "*", &rules), "CE");
        assert_eq!(selection(&['D'], "D", &rules), "");
        assert!(allowed(r"D:\報表\a.xlsx", "DE"));
        assert!(!allowed(r"C:\報表.xlsx", "DE"));
        assert!(!allowed(r"D:\..\a", "D"));
        assert!(!allowed(r"\\host\d", "D"));
    }

    #[test]
    fn deleted_files_do_not_consume_index_slots() {
        let rules = indexed_rules(parse_excludes(r"C:\Temp"));
        let query = request("*.xlsx", &rules.iter().collect::<Vec<_>>());
        assert!(query.lines().any(|line| line.eq_ignore_ascii_case(r"\$Recycle.Bin")));
        assert!(hidden(&rules, r"C:\Temp\report.xlsx"));
        assert!(hidden(&rules, r"D:\$Recycle.Bin\report.xlsx"));
        assert!(!hidden(&rules, r"D:\reports\report.xlsx"));
    }

    #[test]
    fn merge_filtered_paths_in_drive_order() {
        let replies = vec!["D:\\報表\nD:\\$recycle.bin\\x\nC:\\bad\n... 2 more".into(), "E:\\test\n... 8 more".into()];
        assert_eq!(merge(replies, "DE"), Some((vec![r"D:\報表".into(), r"E:\test".into()], "8 more".into())));
        assert_eq!(merge(vec![], "DE"), None);
        assert_eq!(merge(vec![String::new()], "DE"), Some(Default::default()));
    }

    #[test]
    fn invalid_requests_never_start_a_search() {
        for q in ["", "foo\nbar", &"A".repeat(REQUEST_MAX + 1)] {
            assert_eq!(lookup(q, "D", &[]), Some(Default::default()));
        }
        assert_eq!(lookup("abc", "", &[]), Some(Default::default()));
    }
}
