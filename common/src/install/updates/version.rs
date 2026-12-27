/// Parses a strict numeric version token like `v0.8.7` or `0.8.7` into numeric components.
/// Rejects whitespace, signs, quotes, control characters, and trailing arguments.
pub fn parse_ver(s: &str) -> Option<Vec<u64>> {
    let token = s.strip_prefix(['v', 'V']).unwrap_or(s);
    let (base, suffix) = token.split_once('-').map_or((token, None), |(b, r)| (b, Some(r)));
    let mut parts = base.split('.').map(|p| {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        p.parse::<u64>().ok()
    }).collect::<Option<Vec<_>>>()?;
    if let Some(raw) = suffix {
        let revision = raw.parse::<u16>().ok()?;
        if parts.len() != 3 || revision == 0 || raw != revision.to_string() {
            return None;
        }
        parts.push(revision.into());
    }
    Some(parts)
}
