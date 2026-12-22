use crate::native::*;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::*},
    UI::{Controls::*, Shell::*, WindowsAndMessaging::*},
};
fn command(m: u32, w: usize) -> usize {
    if m == WM_COMMAND { w & 65535 } else { 0 }
}
fn actions(u: &Ui, y: i32, x: i32) {
    u.btn(2, "取消", [x - 136, y, 124, 46]);
    u.btn(1, "儲存", [x, y, 124, 46]);
}
fn startup(on: bool) -> io::Result<()> {
    if std::env::args().any(|s| s == "--test-ui") {
        return Ok(());
    }
    let path = std::env::current_exe()?;
    let installed = path
        .to_string_lossy()
        .eq_ignore_ascii_case(r"C:\Program Files\topbar\almanac.exe");
    if installed && on {
        return Ok(());
    }
    unsafe {
        let mut k = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Run").as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut k,
        ) != 0
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let name = wide("TianYunGongCalendar");
        let value = wide(&format!("\"{}\" --tray", path.display()));
        let e = if on {
            RegSetValueExW(
                k,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as _,
            )
        } else {
            RegDeleteValueW(k, name.as_ptr())
        };
        RegCloseKey(k);
        if e != 0 && e != 2 {
            return Err(io::Error::from_raw_os_error(e as i32));
        }
    }
    Ok(())
}
struct Format<'a>(&'a mut Calendar);
impl Panel for Format<'_> {
    fn init(&mut self, u: &mut Ui) {
        u.frame("時鐘格式", 640, 492);
        u.title(9, "工作列時鐘與提醒", [24, 20, 550, 36]);
        for (i, n) in [
            "神明聖誕",
            "初一十五",
            "天赦日",
            "節氣",
            "12 小時制",
            "顯示秒數",
        ]
        .iter()
        .enumerate()
        {
            u.check(
                10 + i as i32,
                n,
                [24 + i as i32 % 3 * 198, 60 + i as i32 / 3 * 42, 186, 40],
                if i == 5 {
                    self.0.secs
                } else {
                    self.0.cfg[0].contains(b"GBSTH"[i] as char)
                },
            );
        }
        for i in 1..=2 {
            u.label(25 + i, &format!("第 {i} 行"), [24, 114 + i * 50, 72, 32]);
            u.edit(
                20 + i,
                &self.0.cfg[i as usize],
                [104, 108 + i * 50, 508, 38],
                80,
            );
        }
        u.label(30,"{日期}   {月日}   {民國}   {曜}   {週}   {星期}   {時間}\r\n{農曆}   {生肖}   {節氣}   {提醒}",[24,266,590,68]);
        for (i, n) in ["精簡", "標準", "完整"].iter().enumerate() {
            u.btn(40 + i as i32, n, [24 + i as i32 * 130, 343, 118, 44]);
        }
        actions(u, 422, 490);
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        match command(m, w) {
            40..=42 => {
                let i = w - 40;
                u.set(
                    21,
                    if i == 0 {
                        "{月日} {時間}"
                    } else {
                        "{日期}({曜}) {時間}"
                    },
                );
                u.set(
                    22,
                    ["{農曆}", "{農曆}  · {提醒}", "{農曆}  {生肖}  · {提醒}"][i],
                );
            }
            1 => {
                if [21, 22].iter().any(|&i| u.text(i).trim().is_empty()) {
                    u.info("請填寫兩行格式。");
                    return true;
                }
                self.0.cfg = vec![
                    "GBSTH"
                        .chars()
                        .enumerate()
                        .filter_map(|(i, c)| u.on(10 + i as i32).then_some(c))
                        .collect(),
                    u.text(21),
                    u.text(22),
                ];
                self.0.secs = u.on(15);
                if self.0.write_clock().is_ok() {
                    u.close(true)
                } else {
                    u.info("無法儲存時間格式。")
                }
            }
            _ => return false,
        }
        true
    }
}
struct Birthday<'a> {
    e: Entry,
    others: &'a [Entry],
    index: Option<usize>,
}
impl Panel for Birthday<'_> {
    fn init(&mut self, u: &mut Ui) {
        u.frame("神明聖誕", 540, 405);
        let e = &self.e;
        for (i, n) in ["神明名稱", "備註"].iter().enumerate() {
            let y = 20 + 55 * i as i32;
            u.label(20 + i as i32, n, [20, y + 6, 94, 36]);
            u.edit(
                10 + i as i32,
                [&e.name, &e.note][i],
                [118, y, 396, 38],
                if i == 0 { 24 } else { 200 },
            );
        }
        for (i, (n, v)) in [("農曆月", e.m), ("日", e.d)].iter().enumerate() {
            let x = 20 + i as i32 * 244;
            u.label(22 + i as i32, n, [x, 142, 92, 30]);
            u.edit(12 + i as i32, &v.to_string(), [x + 98, 136, 104, 38], 2);
        }
        for (i, n) in ["平月", "閏月", "皆可"].iter().enumerate() {
            let id = 30 + i as i32;
            u.add(
                id,
                "BUTTON",
                n,
                [22 + i as i32 * 154, 192, 146, 40],
                WS_TABSTOP | BS_AUTORADIOBUTTON as u32,
            );
            u.send(id, BM_SETCHECK, usize::from(*n == e.leap), 0);
        }
        u.check(14, "啟用", [22, 248, 190, 44], e.on);
        u.check(15, "加入收藏", [260, 248, 200, 44], e.star);
        actions(u, 330, 390);
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        if command(m, w) != 1 {
            return false;
        }
        let e = Entry {
            m: u.text(12).parse().unwrap_or(0),
            d: u.text(13).parse().unwrap_or(0),
            name: u.text(10).trim().to_owned(),
            note: u.text(11),
            leap: if u.on(31) {
                "閏月"
            } else if u.on(32) {
                "皆可"
            } else {
                "平月"
            }
            .into(),
            on: u.on(14),
            star: u.on(15),
        };
        if e.note.contains(char::is_control)
            || e.name.contains(char::is_control)
            || Entry::parse(&e.line()).is_none()
            || self.others.iter().enumerate().any(|(i, x)| {
                Some(i) != self.index
                    && x.m == e.m
                    && x.d == e.d
                    && x.name == e.name
                    && x.leap == e.leap
            })
        {
            u.info("請檢查名稱、月份、日期是否有效或重複。")
        } else {
            self.e = e;
            u.close(true)
        }
        true
    }
}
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
