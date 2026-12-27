include!("ui/tray.rs");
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
include!("ui/events.rs");
