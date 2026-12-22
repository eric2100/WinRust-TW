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
struct Calendar {
    days: Vec<&'static str>,
    items: Vec<Entry>,
    prefs: Prefs,
    cfg: Vec<String>,
    secs: bool,
}
impl Calendar {
    fn load() -> Self {
        static DAYS_DATA: OnceLock<String> = OnceLock::new();
        let s = DAYS_DATA.get_or_init(|| {
            let mut s = String::new();
            flate2::read::GzDecoder::new(&include_bytes!("../days.gz")[..])
                .read_to_string(&mut s)
                .expect("calendar");
            s
        });
        let mut cfg = read("almanac.txt", DEFAULT);
        if cfg.lines().count() != 3 {
            cfg = DEFAULT.into()
        }
        Self {
            days: s.lines().collect(),
            items: read("r5-birthdays.tsv", FEST)
                .lines()
                .filter_map(Entry::parse)
                .collect(),
            prefs: Prefs::parse(&read("r5-prefs", "")).unwrap_or_default(),
            cfg: cfg.lines().map(String::from).collect(),
            secs: !root().join("hide-seconds").exists(),
        }
    }
    fn row(&self, d: Day) -> Vec<&'static str> {
        self.days[(d - date(1899, 12, 1)).num_days() as usize]
            .split('\t')
            .collect()
    }
    fn notice(&self, d: Day, detail: bool) -> String {
        if !valid(d) {
            return String::new();
        }
        let a = self.row(d);
        let f = self.cfg[0].split(':').next().unwrap_or_default();
        let mut notes = vec![];
        let mut add = |s: String| {
            if !s.is_empty() && !notes.contains(&s) {
                notes.push(s)
            }
        };
        if f.contains('T') {
            add(a[2].into())
        }
        let leap = if a[0].contains('閏') {
            "閏月"
        } else {
            "平月"
        };
        let (mon, day) = a[0]
            .split_once('年')
            .unwrap()
            .1
            .trim_start_matches('閏')
            .split_once('月')
            .unwrap();
        let m = MONTHS
            .split_whitespace()
            .position(|v| v == mon)
            .map_or(0, |v| v + 1);
        let n = DAYS
            .split_whitespace()
            .position(|v| v == day)
            .map_or(0, |v| v + 1);
        if f.contains('G') {
            for star in [true, false] {
                for e in &self.items {
                    if e.star == star
                        && e.on
                        && (!self.prefs.stars || star)
                        && e.m == m
                        && e.d == n
                        && (e.leap == "皆可" || e.leap == leap)
                    {
                        let extra = if detail && !e.note.is_empty() {
                            format!("（{}）", e.note)
                        } else {
                            String::new()
                        };
                        add(format!("{}聖誕{}", e.name, extra));
                    }
                }
            }
        }
        if f.contains('S') {
            add(a[5].into())
        }
        if f.contains('B') && (n == 1 || n == 15) {
            add(format!("{day}拜拜"))
        }
        add(a[3].into());
        notes.join("、")
    }
    fn alert(&self, d: Day, now: i32, last: &str) -> (String, String) {
        let head = format!("{}|", d.format("%Y%m%d"));
        let mut sent = if last.starts_with(&head) {
            last.to_owned()
        } else {
            head
        };
        let p = &self.prefs;
        let mut lines = vec![];
        for (enabled, start, k, prefix, day) in [
            (p.same, p.morning, 'M', "今日", d),
            (p.before, p.eve, 'E', "明日", d + Duration::days(1)),
        ] {
            if enabled && !sent.contains(k) && (0..60).contains(&(now - start)) {
                let notice = self.notice(day, true);
                if !notice.is_empty() {
                    lines.push(format!(
                        "{prefix} {}  {}\r\n{notice}",
                        day.format("%-m/%-d"),
                        self.row(day)[0]
                    ));
                    sent.push(k);
                }
            }
        }
        (lines.join("\r\n\r\n"), sent)
    }
    fn brief(&self, d: Day) -> String {
        let mut s = self.notice(d, false);
        let mut prefix = "";
        if s.is_empty() {
            s = self.notice(d + Duration::days(1), false);
            if !s.is_empty() {
                prefix = "明日"
            }
        }
        let mut it = s.split('、');
        let first = it.next().unwrap_or_default();
        let n = it.count();
        format!(
            "{}|{prefix}{first}{}",
            d.format("%Y%m%d"),
            if n > 0 {
                format!(" +{n}")
            } else {
                String::new()
            }
        )
    }
    fn write_clock(&self) -> io::Result<()> {
        save("almanac.txt", &self.cfg.join("\n"))?;
        if !self.secs {
            save("hide-seconds", "")?
        } else if root().join("hide-seconds").exists() {
            fs::remove_file(root().join("hide-seconds"))?
        }
        save("r5-day.txt", &self.brief(today()))
    }
}
