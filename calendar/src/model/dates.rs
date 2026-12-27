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
            flate2::read::GzDecoder::new(&include_bytes!("../../days.gz")[..])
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
