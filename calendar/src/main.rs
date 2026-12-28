#![windows_subsystem = "windows"]
mod native;
include!("model.rs");
include!("panels.rs");
include!("release.rs");
include!("ui.rs");
mod update;
fn main() {
    std::process::exit(run())
}
fn run() -> i32 {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = args.first().map(String::as_str).unwrap_or_default();
    let preview = mode == "--test-ui";
    let qa = preview || mode == "--test" || mode == "--calendar-probe";
    if qa {
        let _ = ROOT.set(std::env::temp_dir().join(format!("WR-qa-{}", std::process::id())));
    }
    if mode == "--calendar-restore" || mode == "--calendar-update" {
        return if args.len() == 2
            && update::run(
                &std::env::current_exe().unwrap(),
                &args[1],
                mode == "--calendar-restore",
            )
            .is_ok()
        {
            0
        } else {
            1
        };
    }
    if mode == "--calendar-probe" && args.get(1).map(String::as_str) != Some(update::CURRENT) {
        return 11;
    }
    let tray_only = matches!(mode, "--tray" | "--resume-tray");
    unsafe {
        let key = wide(if qa {
            "Local\\TianYunGongQA"
        } else {
            "Local\\TianYunGongR5"
        });
        let mut wake = null_mut();
        for _ in 0..100 {
            wake = CreateEventW(null(), 0, 0, key.as_ptr());
            if wake.is_null() {
                return 2;
            }
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break;
            }
            if !mode.starts_with("--resume") {
                if !tray_only {
                    SetEvent(wake);
                }
                CloseHandle(wake);
                return 0;
            }
            CloseHandle(wake);
            wake = null_mut();
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if wake.is_null() {
            return 3;
        }
        let mut cal = Calendar::load();
        if preview {
            cal.prefs.background = false;
        }
        if tray_only && !cal.prefs.background {
            return 0;
        }
        if qa && (cal.row(date(2026, 12, 22))[0] != "丙午年冬月十四" || cal.items.len() != 175)
        {
            return 12;
        }
        if !qa && !tray_only {
            let _ = startup(cal.prefs.background);
        }
        let dark = cal.prefs.dark;
        let mut app = App {
            cal,
            day: if qa {
                date(2026, 12, 22)
            } else {
                today().clamp(date(1900, 1, 1), date(2200, 12, 31))
            },
            wake,
            tray_only,
            qa,
            preview,
            last: -1,
            snooze: None,
            checking: None,
            taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
        };
        let result = dialog(null_mut(), &mut app, dark);
        CloseHandle(wake);
        if result < 0 || qa && !preview && result != 1 {
            4
        } else {
            0
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        let c = Calendar::load();
        assert_eq!(c.days.len(), 110000);
        assert_eq!(c.items.len(), 175);
        let d = date(2026, 12, 22);
        assert_eq!(c.row(d)[0], "丙午年冬月十四");
        assert_eq!(c.row(d)[2], "冬至");
        assert!(c.notice(date(2026, 12, 23), false).contains("十五"));
        assert!(c.notice(date(2201, 1, 1), true).is_empty());
    }
    #[test]
    fn prefs() {
        let mut c = Calendar::load();
        c.prefs = Prefs::default();
        let d = date(2026, 12, 22);
        assert!(!c.alert(d, 479, "").0.contains("今日"));
        let (msg, key) = c.alert(d, 480, "");
        assert!(msg.contains("冬至"));
        assert_eq!(c.alert(d, 481, &key).0, "");
        assert!(c.alert(d, 1200, &key).0.contains("十五"));
        assert_eq!(c.alert(d, 540, "").0, "");
        assert_eq!(c.prefs.line(), "True|True|1200|480|False|True|False|False");
    }
    #[test]
    fn versions() {
        assert!(update::version("0.8.8-10") > update::version("0.8.8-6"));
        assert!(update::version("5.0.2") < update::version("0.8.8-1"));
        assert!(update::version("0.8.8-01").is_none());
    }

    #[test]
    fn all_years_and_custom() {
        let mut c = Calendar::load();
        for y in 1900..=2200 {
            let mut d = date(y, 1, 1);
            let mut terms = 0;
            while d.year() == y {
                let fields = c.row(d);
                assert_eq!(fields.len(), 14);
                terms += usize::from(!fields[2].is_empty());
                d += Duration::days(1);
            }
            assert_eq!(terms, 24, "year {y}");
        }
        let entry = Entry::parse("11\t14\t測試\t備註\t平月\tTrue\tTrue").unwrap();
        assert_eq!(Entry::parse(&entry.line()).unwrap().line(), entry.line());
        c.items = vec![entry];
        c.prefs.stars = true;
        assert!(
            c.notice(date(2026, 12, 22), true)
                .contains("測試聖誕（備註）")
        );
        c.items[0].leap = "閏月".into();
        assert!(!c.notice(date(2026, 12, 22), true).contains("測試"));
        assert!(Prefs::parse("True|True|1440|0|False|True|False|False").is_none());
        assert_eq!(minute("23:59"), Some(1439));
        assert_eq!(minute("24:00"), None);
        assert!(Entry::parse("13\t1\t測試").is_none());
    }

    #[test]
    #[ignore = "requires an interactive Windows session"]
    fn real_tray_alert() {
        let mut cal = Calendar::load();
        let now = Local::now();
        let label = cal.row(today())[0];
        let (month, day) = label
            .split_once('年')
            .unwrap()
            .1
            .trim_start_matches('閏')
            .split_once('月')
            .unwrap();
        let m = MONTHS.split_whitespace().position(|s| s == month).unwrap() + 1;
        let d = DAYS.split_whitespace().position(|s| s == day).unwrap() + 1;
        cal.items = vec![Entry::parse(&format!("{m}\t{d}\t測試提醒\t\t皆可")).unwrap()];
        cal.prefs.before = false;
        cal.prefs.sound = false;
        cal.prefs.morning = now.num_seconds_from_midnight() as i32 / 60;
        put("daily", "0").unwrap();
        let t = std::thread::spawn(move || unsafe {
            let mut seen = 0;
            let own = |title: &str| {
                let h = FindWindowW(null(), wide(title).as_ptr());
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                if pid == std::process::id() {
                    h
                } else {
                    null_mut()
                }
            };
            for _ in 0..65 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let popup = own("西螺天云宮萬年曆提醒");
                if !popup.is_null() {
                    let mut b = [0u16; 512];
                    let n = GetDlgItemTextW(popup, 10, b.as_mut_ptr(), 512);
                    if String::from_utf16_lossy(&b[..n as usize]).contains("測試提醒聖誕") {
                        seen += 1;
                    }
                    PostMessageW(popup, WM_CLOSE, 0, 0);
                }
            }
            let h = own(&format!(
                "西螺天云宮萬年曆  ·  流浪翰自製版 {}",
                update::CURRENT
            ));
            assert!(!h.is_null());
            let hidden = IsWindowVisible(h) == 0;
            PostMessageW(h, WM_APP + 99, 1, 0);
            (seen, hidden)
        });
        unsafe {
            let wake = CreateEventW(null(), 0, 0, null());
            let mut app = App {
                cal,
                day: today(),
                wake,
                tray_only: true,
                qa: false,
                preview: false,
                last: -1,
                snooze: None,
                checking: None,
                taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            };
            dialog(null_mut(), &mut app, false);
            CloseHandle(wake);
            assert_eq!(t.join().unwrap(), (1, true));
            assert!(read("r5-sent", "").ends_with("|M"));
        }
    }
}
mod private_settings;

#[test]
fn calendar_only_reloads_when_idle_in_tray() {
    assert!(idle_for_reload(false, false, false, false, false));
    for i in 0..5 {
        assert!(!idle_for_reload(i==0, i==1, i==2, i==3, i==4));
    }
}
