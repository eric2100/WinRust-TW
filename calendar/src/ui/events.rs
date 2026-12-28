fn idle_for_reload(visible: bool, dialog: bool, checking: bool, snoozed: bool, menu: bool) -> bool {
    !(visible || dialog || checking || snoozed || menu)
}

// Reminders can be separate, unowned modal windows. Include those too.
fn calendar_can_exit(app: &App, h: HWND) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    unsafe extern "system" fn hidden(h: HWND, _: isize) -> i32 {
        unsafe { (IsWindowVisible(h) == 0) as i32 }
    }
    unsafe {
        let mut state: GUITHREADINFO = std::mem::zeroed();
        state.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        let tid = GetCurrentThreadId();
        !app.qa && app.cal.prefs.background && idle_for_reload(
            IsWindowVisible(h) != 0,
            IsWindowEnabled(h) == 0 || EnumThreadWindows(tid, Some(hidden), 0) == 0,
            app.checking.is_some(), app.snooze.is_some(),
            GetGUIThreadInfo(tid, &mut state) == 0 || state.flags != 0 || !state.hwndCapture.is_null(),
        )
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
        if m >= 0xc000 && w == 0 && l == 0 {
            static RELOAD: OnceLock<u32> = OnceLock::new();
            let msg = *RELOAD.get_or_init(|| unsafe { RegisterWindowMessageW(wide("WinRust.TW.ReloadIfIdle.v1").as_ptr()) });
            if m == msg && calendar_can_exit(self, u.h) {
                u.close(true);
                unsafe { SetWindowLongPtrW(u.h, 0, 0x5752); } // DWLP_MSGRESULT for a dialog procedure
                return true;
            }
        }
        if m == WM_WINDOWPOSCHANGING && self.tray_only && l != 0 {
            unsafe {
                let pos = &mut *(l as *mut WINDOWPOS);
                pos.flags = (pos.flags & !SWP_SHOWWINDOW) | SWP_NOACTIVATE;
            }
        }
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
                self.tray_only = false;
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
                            *s = s.replace(t, "{時間}");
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
