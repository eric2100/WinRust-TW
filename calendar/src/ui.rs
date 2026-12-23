const TRAY: u32 = WM_APP + 50;
fn copy_text(buf: &mut [u16], text: &str) {
    let n = buf.len() - 1;
    for (c, v) in buf.iter_mut().take(n).zip(text.encode_utf16()) {
        *c = v
    }
}
fn tray(u: &Ui) -> NOTIFYICONDATAW {
    let mut n = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as _,
        hWnd: u.h,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: TRAY,
        hIcon: unsafe { LoadIconW(GetModuleHandleW(null()), 1usize as _) },
        ..Default::default()
    };
    copy_text(&mut n.szTip, "西螺天云宮萬年曆");
    n
}
fn balloon(u: &Ui, text: &str) {
    let mut n = tray(u);
    n.uFlags = NIF_INFO;
    copy_text(&mut n.szInfoTitle, "西螺天云宮萬年曆");
    copy_text(&mut n.szInfo, text);
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &n);
    }
}
fn show(u: &Ui) {
    unsafe {
        ShowWindow(u.h, SW_RESTORE);
        SetForegroundWindow(u.h);
    }
}
struct Alarm {
    msg: String,
    snooze: bool,
    open: bool,
}
impl Panel for Alarm {
    fn init(&mut self, u: &mut Ui) {
        u.frame("西螺天云宮萬年曆提醒", 486, 262);
        u.title(9, "祭拜提醒", [20, 12, 440, 36]);
        text_area(u, 10, [20, 52, 446, 128], &self.msg);
        u.btn(11, "查看月曆", [20, 196, 138, 46]);
        u.btn(12, "10 分鐘後提醒", [166, 196, 162, 46]);
        u.btn(2, "關閉", [336, 196, 130, 46]);
        unsafe {
            let mut r = RECT::default();
            let mut a = RECT::default();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut a as *mut RECT).cast(), 0);
            GetWindowRect(u.h, &mut r);
            SetWindowPos(
                u.h,
                HWND_TOPMOST,
                a.right - r.right + r.left - 16,
                a.bottom - r.bottom + r.top - 16,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        match command(m, w) {
            11 => self.open = true,
            12 => self.snooze = true,
            _ => return false,
        }
        u.close(true);
        true
    }
}
struct App {
    cal: Calendar,
    day: Day,
    wake: HANDLE,
    tray_only: bool,
    qa: bool,
    preview: bool,
    last: i64,
    snooze: Option<(i64, String)>,
    checking: Option<Check>,
    taskbar: u32,
}
fn monday_id(d: Day) -> usize {
    d.weekday().num_days_from_sunday() as usize
}
fn week(d: Day) -> char {
    "日一二三四五六".chars().nth(monday_id(d)).unwrap()
}
impl App {
    fn clock(&self, u: &Ui) {
        let n = Local::now();
        let half = self.cal.cfg[0]
            .split(':')
            .next()
            .unwrap_or_default()
            .contains('H');
        let h = if half {
            format!(
                "{}{}",
                if n.hour() < 12 { "上午" } else { "下午" },
                n.hour12().1
            )
        } else {
            n.format("%H").to_string()
        };
        u.set(
            8,
            &format!(
                "{h}{}",
                n.format(if self.cal.secs { ":%M:%S" } else { ":%M" })
            ),
        );
        u.set(10, if half { "12 小時制" } else { "24 小時制" });
        u.set(
            11,
            if self.cal.secs {
                "秒數：開"
            } else {
                "秒數：關"
            },
        );
    }
    fn draw(&self, u: &Ui) {
        let d = self.day;
        let cal = &self.cal;
        let first = d.with_day(1).unwrap();
        u.set(14, &format!("{} 年 {} 月", d.year(), d.month()));
        u.set(19, &d.format("%F").to_string());
        for i in 0..42 {
            let date = first + Duration::days(i - monday_id(first) as i64);
            let id = i as i32 + 100;
            let active = date.month() == d.month();
            u.enable(id, active);
            if !active {
                u.set(id, "");
                continue;
            }
            let row = cal.row(date);
            let day = row[0].split('月').next_back().unwrap_or("");
            let s = cal.notice(date, false);
            let item = s
                .split('、')
                .next()
                .unwrap_or("")
                .replace("聖誕", "")
                .replace("拜拜", "");
            let tag = if item.is_empty() { day } else { &item };
            let short = if tag.chars().count() > 4 {
                format!("{}…", tag.chars().take(3).collect::<String>())
            } else {
                tag.into()
            };
            u.set(
                id,
                &format!(
                    "{}{}\n{short}",
                    if date == d {
                        "✓ "
                    } else if date == today() {
                        "今 "
                    } else {
                        ""
                    },
                    date.day()
                ),
            );
        }
        let r = cal.row(d);
        u.set(
            20,
            &format!("{} 月 {} 日   星期{}", d.month(), d.day(), week(d)),
        );
        u.set(21, &format!("{}   ·   {}年", r[0], r[1]));
        let mut prev = d;
        let mut next = d + Duration::days(1);
        while cal.row(prev)[2].is_empty() {
            prev -= Duration::days(1)
        }
        while cal.row(next)[2].is_empty() {
            next += Duration::days(1)
        }
        u.set(
            22,
            &format!(
                "{} {}  →  {} {}（還有 {} 天）",
                cal.row(prev)[2],
                prev.format("%-m/%-d"),
                cal.row(next)[2],
                next.format("%-m/%-d"),
                (next - d).num_days()
            ),
        );
        let mut note = cal.notice(d, true);
        if note.is_empty() {
            let tomorrow = cal.notice(d + Duration::days(1), true);
            note = if tomorrow.is_empty() {
                "今天與明天沒有提醒".into()
            } else {
                format!("明日  {tomorrow}")
            }
        }
        u.set(23,&format!("{note}\r\n\r\n{}年 {}   {}\r\n{}\r\n{}\r\n\r\n宜   {}\r\n\r\n忌   {}\r\n\r\n吉神   {}\r\n凶煞   {}",r[0].split('年').next().unwrap_or(""),r[6],r[12],r[11],r[13],r[7],r[8],r[9],r[10]));
        let soon = (1..=35)
            .map(|i| d + Duration::days(i))
            .filter_map(|dd| {
                let n = cal.notice(dd, false);
                (!n.is_empty()).then(|| {
                    format!(
                        "{}  {}",
                        dd.format("%m/%d"),
                        n.split('、').next().unwrap_or("")
                    )
                })
            })
            .take(3)
            .collect::<Vec<_>>();
        u.set(24, &format!("近期提醒    {}", soon.join("     ")));
        self.clock(u);
    }
    fn tick(&mut self, u: &Ui) {
        let now = Local::now();
        if unsafe { WaitForSingleObject(self.wake, 0) } == 0 {
            show(u)
        }
        if unsafe { IsWindowVisible(u.h) } != 0 {
            self.clock(u)
        }
        if self.last != now.timestamp() / 60 {
            self.last = now.timestamp() / 60;
            let d = now.date_naive();
            let _ = save("r5-day.txt", &self.cal.brief(d));
            let (mut msg, sent) = self.cal.alert(
                d,
                now.num_seconds_from_midnight() as i32 / 60,
                &read("r5-sent", ""),
            );
            if !msg.is_empty() && save("r5-sent", &sent).is_err() {
                return;
            }
            if let Some((at, _)) = &self.snooze
                && (*at <= now.timestamp() || !msg.is_empty())
            {
                msg = format!("{}\r\n{msg}", self.snooze.take().unwrap().1)
            }
            if !msg.is_empty() {
                if self.cal.prefs.sound {
                    unsafe {
                        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(
                            MB_ICONASTERISK,
                        );
                    }
                }
                let mut alert = Alarm {
                    msg,
                    snooze: false,
                    open: false,
                };
                dialog(null_mut(), &mut alert, u.dark);
                if alert.open {
                    show(u);
                    self.day = d + Duration::days(i64::from(alert.msg.starts_with("明日")));
                    self.draw(u)
                }
                if alert.snooze {
                    self.snooze = Some((Local::now().timestamp() + 600, alert.msg));
                }
            }
            if now.hour() == 0 && now.minute() == 0 {
                if self.day == d - Duration::days(1) {
                    self.day = d
                }
                self.draw(u);
            }
        }
        if self.checking.is_some() || now.second() < 2 {
            poll(u, &mut self.checking, now, self.snooze.is_some())
        }
    }
    fn menu(&mut self, u: &Ui) {
        unsafe {
            let m = CreatePopupMenu();
            let prev = update::previous();
            for (id, text) in [
                (1, "開啟萬年曆"),
                (2, "立即檢查 GitHub 更新"),
                (3, "更新設定與紀錄"),
                (4, "還原上一版"),
                (6, "版本與設定備份"),
                (5, "結束提醒"),
            ] {
                AppendMenuW(
                    m,
                    if id == 4 && prev.is_none() || (id == 2 || id == 4) && self.checking.is_some()
                    {
                        MF_GRAYED
                    } else {
                        0
                    },
                    id,
                    wide(text).as_ptr(),
                );
            }
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(u.h);
            let id = TrackPopupMenu(
                m,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                0,
                u.h,
                null(),
            );
            DestroyMenu(m);
            PostMessageW(u.h, WM_NULL, 0, 0);
            match id {
                1 => show(u),
                2 => self.checking = Some(start_check(true)),
                3 => {
                    dialog(u.h, &mut UpdateOptions, u.dark);
                }
                4 => {
                    if let Some(v) = prev
                        && u.yes(&format!("要還原萬年曆 {v} 嗎？"))
                    {
                        install(u, &v, true)
                    }
                }
                6 => {
                    if dialog(u.h, &mut private_settings::Settings, u.dark) == 1 {
                        self.cal = Calendar::load();
                        self.draw(u);
                    }
                }
                5 => u.close(true),
                _ => (),
            }
        }
    }
}
impl Panel for App {
    fn init(&mut self, u: &mut Ui) {
        u.frame(
            &format!("西螺天云宮萬年曆  ·  流浪翰自製版 {}", update::CURRENT),
            1120,
            692,
        );
        u.title(7, "西螺天云宮  萬年曆", [22, 22, 228, 38]);
        u.title(8, "", [256, 22, 181, 38]);
        for (i, (x, width, s)) in [
            (430, 134, ""),
            (574, 128, ""),
            (712, 208, "神明聖誕與提醒"),
            (930, 164, "進階格式"),
        ]
        .iter()
        .enumerate()
        {
            u.btn(10 + i as i32, s, [*x, 14, *width, 48]);
        }
        u.title(14, "", [22, 92, 172, 38]);
        u.btn(15, "上個月", [198, 82, 88, 44]);
        u.btn(16, "今天", [292, 82, 78, 44]);
        u.btn(17, "下個月", [376, 82, 88, 44]);
        u.edit(19, "", [472, 85, 124, 38], 10);
        u.btn(18, "前往", [602, 82, 68, 44]);
        for (i, n) in "日一二三四五六".chars().enumerate() {
            u.label(
                50 + i as i32,
                &n.to_string(),
                [60 + i as i32 * 93, 146, 65, 26],
            );
        }
        for i in 0..42 {
            u.btn(100 + i, "", [22 + i % 7 * 93, 178 + i / 7 * 67, 89, 62]);
        }
        u.title(20, "", [700, 86, 396, 34]);
        u.title(21, "", [700, 130, 396, 34]);
        u.label(22, "", [700, 175, 400, 36]);
        text_area(u, 23, [700, 214, 394, 360], "");
        u.label(24, "", [24, 600, 1060, 36]);
        u.label(
            25,
            "1900–2100 年   /   2101–2200 年為推算值。聖誕與宜忌僅供民俗參考，請以各宮廟公告為準。",
            [24, 644, 1070, 34],
        );
        self.draw(u);
        unsafe {
            let n = tray(u);
            SendMessageW(u.h, WM_SETICON, 0, n.hIcon as _);
            SendMessageW(u.h, WM_SETICON, 1, n.hIcon as _);
            if !self.qa {
                Shell_NotifyIconW(NIM_ADD, &n);
            }
            SetTimer(u.h, 1, 500, None);
            if self.tray_only {
                SetTimer(u.h, 2, 50, None);
            }
        }
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, l: isize) -> bool {
        if m == WM_DESTROY && !self.qa {
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &tray(u));
            }
            return false;
        }
        #[cfg(test)]
        if m == WM_APP + 99 {
            u.close(true);
            return true;
        }
        if m == WM_TIMER && w == 2 {
            unsafe {
                KillTimer(u.h, 2);
                ShowWindow(u.h, SW_HIDE);
            }
            return true;
        }
        if m == WM_TIMER {
            if self.preview {
                self.clock(u);
            } else if self.qa {
                u.close(true)
            } else {
                self.tick(u)
            }
            return true;
        }
        if m == self.taskbar && !self.qa {
            unsafe {
                Shell_NotifyIconW(NIM_ADD, &tray(u));
            }
            return true;
        }
        if m == TRAY {
            match l as u32 {
                WM_LBUTTONDBLCLK => show(u),
                WM_RBUTTONUP => self.menu(u),
                _ => (),
            }
            return true;
        }
        if (m == WM_CLOSE || m == WM_COMMAND && w == 2)
            && !self.preview
            && self.cal.prefs.background
        {
            unsafe {
                ShowWindow(u.h, SW_HIDE);
            }
            return true;
        }
        match command(m, w) {
            10 | 11 => {
                // Only a visible clock button can change a persisted preference.
                if !clock_click(w, l, unsafe { GetDlgItem(u.h, w as i32) } as isize, unsafe {
                    IsWindowVisible(u.h) != 0
                }) {
                    return true;
                }
                if w == 10 {
                    let half = !self.cal.cfg[0].contains('H');
                    self.cal.cfg[0] = self.cal.cfg[0].replace('H', "");
                    if half {
                        self.cal.cfg[0].insert(0, 'H')
                    }
                    for s in &mut self.cal.cfg[1..] {
                        for t in ["{12時}", "{24時}", "{12EN}", "{中文時間}"] {
                            *s = s.replace(t, if half { "{12時}" } else { "{24時}" });
                        }
                    }
                } else {
                    self.cal.secs = !self.cal.secs
                }
                if self.cal.write_clock().is_err() {
                    u.info("無法儲存設定。")
                }
            }
            12 => {
                let mut man = Manage {
                    items: self.cal.items.clone(),
                    prefs: self.cal.prefs.clone(),
                    visible: vec![],
                };
                if dialog(u.h, &mut man, u.dark) == 1 {
                    self.cal.items = man.items;
                    self.cal.prefs = man.prefs;
                    self.last = -1;
                }
            }
            13 => {
                dialog(u.h, &mut Format(&mut self.cal), u.dark);
            }
            15 => self.day = self.day.checked_sub_months(chrono::Months::new(1)).unwrap(),
            16 => self.day = today(),
            17 => self.day = self.day.checked_add_months(chrono::Months::new(1)).unwrap(),
            18 => {
                if let Ok(d) = Day::parse_from_str(&u.text(19), "%F")
                    && valid(d)
                {
                    self.day = d
                } else {
                    u.info("請輸入 1900-01-01 至 2200-12-31 之間的日期。");
                    return true;
                }
            }
            100..=141 => {
                let first = self.day.with_day(1).unwrap();
                self.day = first + Duration::days((w - 100) as i64 - monday_id(first) as i64);
            }
            _ => return false,
        }
        self.day = self.day.clamp(date(1900, 1, 1), date(2200, 12, 31));
        self.draw(u);
        true
    }
}

fn clock_click(id: usize, sender: isize, button: isize, visible: bool) -> bool {
    visible && matches!(id, 10 | 11) && sender != 0 && sender == button
}

#[test]
fn only_visible_clock_buttons_change_preferences() {
    assert!(!clock_click(10, 0, 8, false));
    assert!(!clock_click(10, 8, 8, false));
    assert!(!clock_click(10, 0, 8, true));
    assert!(!clock_click(10 + 65536, 8, 8, true));
    assert!(clock_click(10, 8, 8, true));
    assert!(clock_click(11, 9, 9, true));
}
