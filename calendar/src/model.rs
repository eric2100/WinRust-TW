use chrono::{Datelike, Duration, Local, NaiveDate as Day, Timelike};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};
const DEFAULT: &str = "GBST\n{日期}({曜}) {時間}\n{農曆}  · {提醒}";
const FEST: &str = include_str!("../birthdays.tsv");
const MONTHS: &str = "正 二 三 四 五 六 七 八 九 十 冬 臘";
const DAYS: &str = "初一 初二 初三 初四 初五 初六 初七 初八 初九 初十 十一 十二 十三 十四 十五 十六 十七 十八 十九 二十 廿一 廿二 廿三 廿四 廿五 廿六 廿七 廿八 廿九 三十";
static ROOT: OnceLock<PathBuf> = OnceLock::new();
fn root() -> &'static Path {
    ROOT.get_or_init(|| {
        if cfg!(test) {
            std::env::temp_dir().join(format!("calendar-qa-{}", std::process::id()))
        } else {
            PathBuf::from(std::env::var_os("APPDATA").expect("APPDATA")).join("WinRust")
        }
    })
}
fn read(key: &str, def: &str) -> String {
    fs::read_to_string(root().join(key))
        .ok()
        .filter(|s| s.len() < 512000)
        .unwrap_or_else(|| def.to_string())
}
fn save(key: &str, value: &str) -> io::Result<()> {
    fs::create_dir_all(root())?;
    let dst = root().join(key);
    if fs::read(&dst).ok().as_deref() == Some(value.as_bytes()) {
        return Ok(());
    }
    let tmp = root().join(format!("{}.{}.tmp", key, std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let r = (|| {
        f.write_all(value.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, dst)
    })();
    if r.is_err() {
        let _ = fs::remove_file(tmp);
    }
    r
}
fn date(y: i32, m: u32, d: u32) -> Day {
    Day::from_ymd_opt(y, m, d).unwrap()
}
fn today() -> Day {
    Local::now().date_naive()
}
fn valid(d: Day) -> bool {
    (1900..=2200).contains(&d.year())
}
fn flag(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}
fn time(n: i32) -> String {
    format!("{:02}:{:02}", n / 60, n % 60)
}
fn minute(s: &str) -> Option<i32> {
    let (h, m) = s.split_once(':')?;
    let n = h
        .parse::<i32>()
        .ok()?
        .checked_mul(60)?
        .checked_add(m.parse::<i32>().ok()?)?;
    ((0..1440).contains(&n) && time(n) == s).then_some(n)
}
#[derive(Clone, Default)]
struct Entry {
    m: usize,
    d: usize,
    name: String,
    note: String,
    leap: String,
    on: bool,
    star: bool,
}
impl Entry {
    fn parse(s: &str) -> Option<Self> {
        let v = s.split('\t').collect::<Vec<_>>();
        if v.len() < 3 {
            return None;
        }
        let m = v[0].parse().ok()?;
        let d = v[1].parse().ok()?;
        if !(1..=12).contains(&m)
            || !(1..=30).contains(&d)
            || v[2].trim().is_empty()
            || v[2].chars().count() > 24
        {
            return None;
        }
        Some(Self {
            m,
            d,
            name: v[2].into(),
            note: v.get(3).unwrap_or(&"").to_string(),
            leap: v.get(4).unwrap_or(&"平月").to_string(),
            on: v.get(5).unwrap_or(&"True") == &"True",
            star: v.get(6) == Some(&"True"),
        })
    }
    fn line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.m,
            self.d,
            self.name,
            self.note,
            self.leap,
            flag(self.on),
            flag(self.star)
        )
    }
}
#[derive(Clone)]
struct Prefs {
    before: bool,
    same: bool,
    eve: i32,
    morning: i32,
    sound: bool,
    background: bool,
    dark: bool,
    stars: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            before: true,
            same: true,
            eve: 1200,
            morning: 480,
            sound: false,
            background: true,
            dark: false,
            stars: false,
        }
    }
}
impl Prefs {
    fn parse(s: &str) -> Option<Self> {
        let v = s.split('|').collect::<Vec<_>>();
        if v.len() != 8 {
            return None;
        }
        let eve = v[2].parse().ok()?;
        let morning = v[3].parse().ok()?;
        if !(0..1440).contains(&eve) || !(0..1440).contains(&morning) {
            return None;
        }
        Some(Self {
            before: v[0] == "True",
            same: v[1] == "True",
            eve,
            morning,
            sound: v[4] == "True",
            background: v[5] == "True",
            dark: v[6] == "True",
            stars: v[7] == "True",
        })
    }
    fn line(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            flag(self.before),
            flag(self.same),
            self.eve,
            self.morning,
            flag(self.sound),
            flag(self.background),
            flag(self.dark),
            flag(self.stars)
        )
    }
}
include!("model/dates.rs");
