const PREFIX: &str = "calendar-WinRust-R5-Private-";
fn pref(name: &str, default: &str) -> String {
    read(&format!("{PREFIX}{name}"), default)
}
fn put(name: &str, value: &str) -> io::Result<()> {
    save(&format!("{PREFIX}{name}"), value)
}
fn history(msg: &str) {
    let log = format!(
        "{}  {msg}\r\n{}",
        Local::now().format("%Y/%m/%d %T"),
        pref("history", "")
    );
    let _ = put("history", &log.chars().take(8000).collect::<String>());
}
fn text_area(u: &Ui, id: i32, r: [i32; 4], v: &str) {
    u.add(
        id,
        "EDIT",
        v,
        r,
        WS_TABSTOP | WS_VSCROLL | ES_READONLY as u32 | ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32,
    );
}
struct UpdateOptions;
impl Panel for UpdateOptions {
    fn init(&mut self, u: &mut Ui) {
        u.frame("萬年曆更新", 644, 530);
        u.title(
            9,
            &format!("西螺天云宮萬年曆  {}", update::CURRENT),
            [22, 16, 600, 36],
        );
        u.check(
            10,
            "每天從 GitHub 檢查萬年曆新版",
            [22, 60, 413, 44],
            pref("daily", "1") == "1",
        );
        u.edit(11, &pref("time", "09:00"), [470, 62, 136, 38], 5);
        u.check(
            12,
            "在背景自動安裝已驗證的新版",
            [22, 112, 580, 44],
            pref("install", "0") == "1",
        );
        let skip = pref("skip", "");
        u.check(
            13,
            &format!("取消略過版本 {skip}"),
            [22, 158, 580, 44],
            false,
        );
        u.enable(13, !skip.is_empty());
        text_area(
            u,
            14,
            [22, 212, 600, 222],
            &format!("{}\r\n{}", pref("history", ""), pref("notes", "")),
        );
        actions(u, 459, 494);
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        if command(m, w) != 1 {
            return false;
        }
        if minute(&u.text(11)).is_none() {
            u.info("請輸入有效的時間，如 09:00。");
            return true;
        }
        for (k, v) in [("daily", u.on(10)), ("install", u.on(12))] {
            if put(k, if v { "1" } else { "0" }).is_err() {
                u.info("無法儲存設定。");
                return true;
            }
        }
        if put("time", &u.text(11)).is_ok() && (!u.on(13) || put("skip", "").is_ok()) {
            u.close(true)
        }
        true
    }
}
fn installer(v: &str, restore: bool) -> bool {
    unsafe {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let path = wide(&exe.to_string_lossy());
        let verb = wide(if exe.starts_with(r"C:\Program Files") {
            "runas"
        } else {
            "open"
        });
        let args = wide(&format!(
            "--calendar-{} {v}",
            if restore { "restore" } else { "update" }
        ));
        let mut s = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as _,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: verb.as_ptr(),
            lpFile: path.as_ptr(),
            lpParameters: args.as_ptr(),
            nShow: SW_HIDE,
            ..Default::default()
        };
        if ShellExecuteExW(&mut s) == 0 || s.hProcess.is_null() {
            return false;
        }
        let mut status = 1;
        let ok = WaitForSingleObject(s.hProcess, INFINITE) == 0
            && GetExitCodeProcess(s.hProcess, &mut status) != 0
            && status == 0;
        CloseHandle(s.hProcess);
        ok
    }
}
struct Check {
    rx: std::sync::mpsc::Receiver<io::Result<(String, serde_json::Value)>>,
    manual: bool,
}
fn start_check(manual: bool) -> Check {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(update::latest());
    });
    Check { rx, manual }
}
fn install(u: &Ui, v: &str, restore: bool) {
    if installer(v, restore) {
        history(&format!("已切換至 {v}"));
        if restore {
            let _ = put("skip", update::CURRENT);
        }
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe)
                .arg(if unsafe { IsWindowVisible(u.h) } != 0 {
                    "--resume"
                } else {
                    "--resume-tray"
                })
                .spawn();
        }
        u.close(true)
    } else {
        history("更新或還原未完成");
        u.info("更新或還原未完成，原版已保留。")
    }
}
fn poll(u: &Ui, checking: &mut Option<Check>, now: chrono::DateTime<Local>, blocked: bool) {
    if blocked {
        return;
    }
    if let Some(c) = checking {
        let Ok(result) = c.rx.try_recv() else { return };
        let manual = c.manual;
        *checking = None;
        let Ok((v, r)) = result else {
            history("無法檢查更新");
            if manual {
                u.info("無法取得私人版更新，請確認網路及 GitHub 權限。")
            }
            return;
        };
        let notes = r["body"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(4000)
            .collect::<String>();
        let _ = put("notes", &format!("GitHub {v}\r\n{notes}"));
        if update::version(&v) <= update::version(update::CURRENT) {
            if manual {
                u.info("目前沒有更新版本。")
            }
            return;
        }
        if !manual && (pref("skip", "") == v || pref("daily", "1") != "1") {
            return;
        }
        if manual {
            let ans = unsafe {
                MessageBoxW(
                    u.h,
                    wide(&format!(
                        "要安裝萬年曆 {v} 嗎？\r\n選「否」會略過此版。\r\n{notes}"
                    ))
                    .as_ptr(),
                    wide("GitHub 更新").as_ptr(),
                    MB_YESNOCANCEL | MB_DEFBUTTON3,
                )
            };
            if ans == IDNO {
                let _ = put("skip", &v);
            }
            if ans != IDYES {
                return;
            }
        } else if pref("install", "0") != "1"
            || unsafe { IsWindowVisible(u.h) != 0 }
            || std::env::current_exe().is_ok_and(|p| p.starts_with(r"C:\Program Files"))
                && unsafe { IsUserAnAdmin() == 0 }
        {
            history(&format!("新版 {v} 可供安裝"));
            balloon(u, &format!("已有新版 {v}，請從常駐圖示檢查更新。"));
            return;
        }
        install(u, &v, false);
    } else {
        let day = now.format("%F").to_string();
        if pref("daily", "1") == "1"
            && pref("day", "") != day
            && minute(&pref("time", "09:00"))
                .is_some_and(|m| now.num_seconds_from_midnight() / 60 >= m as u32)
            && put("day", &day).is_ok()
        {
            *checking = Some(start_check(false));
        }
    }
}
