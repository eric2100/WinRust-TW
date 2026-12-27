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
include!("panels/manage.rs");
