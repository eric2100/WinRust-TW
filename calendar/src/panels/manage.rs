struct Manage {
    items: Vec<Entry>,
    prefs: Prefs,
    visible: Vec<usize>,
}
impl Manage {
    fn list(&mut self, u: &Ui) {
        let q = u.text(10);
        u.send(11, LB_RESETCONTENT, 0, 0);
        self.visible.clear();
        for (i, e) in self.items.iter().enumerate() {
            let v = format!(
                "{}  {:02}/{:02}   {}   {}   {}   {}",
                if e.star { "★" } else { "　" },
                e.m,
                e.d,
                e.name,
                e.leap,
                if e.on { "" } else { "停用" },
                e.note
            );
            if v.contains(&q) {
                self.visible.push(i);
                u.send(11, LB_ADDSTRING, 0, wide(&v).as_ptr() as _);
            }
        }
        u.set(9, &format!("神明聖誕   ·   {} 筆", self.visible.len()));
    }
}
impl Panel for Manage {
    fn init(&mut self, u: &mut Ui) {
        u.frame("神明聖誕與提醒", 862, 548);
        u.title(9, "神明聖誕", [22, 18, 425, 38]);
        u.edit(10, "", [22, 66, 486, 36], 80);
        u.send(10, EM_SETCUEBANNER, 1, wide("搜尋神明或日期").as_ptr() as _);
        u.add(
            11,
            "LISTBOX",
            "",
            [22, 112, 486, 276],
            WS_TABSTOP | WS_VSCROLL | WS_BORDER | LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32,
        );
        for (i, n) in ["新增", "編輯", "移除", "還原內建"].iter().enumerate() {
            u.btn(12 + i as i32, n, [22 + i as i32 * 124, 399, 114, 44]);
        }
        u.title(19, "提醒時間", [544, 18, 280, 38]);
        let p = &self.prefs;
        for (i, (name, b)) in [
            ("前一天", p.before),
            ("當天", p.same),
            ("只提醒收藏的神明", p.stars),
            ("播放提示音", p.sound),
            ("關閉視窗後繼續提醒", p.background),
            ("深色模式", p.dark),
        ]
        .iter()
        .enumerate()
        {
            u.check(
                20 + i as i32,
                name,
                [544, 62 + 52 * i as i32, if i < 2 { 142 } else { 292 }, 44],
                *b,
            );
        }
        u.edit(30, &time(p.eve), [688, 66, 140, 36], 5);
        u.edit(31, &time(p.morning), [688, 118, 140, 36], 5);
        u.label(
            32,
            "時間使用 24 小時制，如 08:00。\r\n切換外觀後，重新開啟萬年曆生效。",
            [544, 380, 302, 76],
        );
        actions(u, 474, 708);
        self.list(u);
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        let cmd = command(m, w);
        match cmd {
            10 if w >> 16 == EN_CHANGE as usize => self.list(u),
            11..=14 if cmd != 11 || w >> 16 == LBN_DBLCLK as usize => {
                let index = self
                    .visible
                    .get(u.send(11, LB_GETCURSEL, 0, 0) as usize)
                    .copied();
                if cmd != 12 && index.is_none() {
                    return true;
                }
                if cmd == 14 {
                    if u.yes("要移除這筆聖誕嗎？") {
                        self.items.remove(index.unwrap());
                    }
                } else {
                    let i = if cmd == 12 { None } else { index };
                    let mut b = Birthday {
                        e: i.map(|x| self.items[x].clone())
                            .unwrap_or_else(|| Entry::parse("1\t1\t新神明").unwrap()),
                        others: &self.items,
                        index: i,
                    };
                    if dialog(u.h, &mut b, u.dark) == 1 {
                        if let Some(j) = i {
                            self.items[j] = b.e
                        } else {
                            self.items.push(b.e)
                        }
                        self.items.sort_by_key(|e| (e.m, e.d));
                    }
                }
                self.list(u);
            }
            15 => {
                if u.yes("還原內建清單會取代自訂項目，確定繼續？") {
                    self.items = FEST.lines().filter_map(Entry::parse).collect();
                    self.list(u);
                }
            }
            1 => {
                let (Some(eve), Some(morning)) = (minute(&u.text(30)), minute(&u.text(31))) else {
                    u.info("請使用 24 小時格式，如 20:00。");
                    return true;
                };
                self.prefs = Prefs {
                    before: u.on(20),
                    same: u.on(21),
                    stars: u.on(22),
                    sound: u.on(23),
                    background: u.on(24),
                    dark: u.on(25),
                    eve,
                    morning,
                };
                let lines = self
                    .items
                    .iter()
                    .map(Entry::line)
                    .collect::<Vec<_>>()
                    .join("\n");
                if save("r5-birthdays.tsv", &lines)
                    .and_then(|_| save("r5-prefs", &self.prefs.line()))
                    .and_then(|_| startup(self.prefs.background))
                    .is_ok()
                {
                    u.close(true)
                } else {
                    u.info("部分設定未能儲存，請確認寫入權限。")
                }
            }
            _ => return false,
        }
        true
    }
}
