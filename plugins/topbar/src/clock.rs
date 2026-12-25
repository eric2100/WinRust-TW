//! topbar: clock texts, their settings, and the Discord badge.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

thread_local! {
    pub(super) static SHOW_SECONDS: Cell<bool> = const { Cell::new(true) };
    pub(super) static DISCORD: RefCell<Vec<(HWND, u32)>> = const { RefCell::new(Vec::new()) }; // Discord windows with unread messages and how many
    pub(super) static CLOCK_CFG: Cell<(u64, (Option<i32>, Option<bool>))> = const { Cell::new((u64::MAX, (None, None))) };
}

thread_local! {
    static ALMANAC: RefCell<(u64,String)> = const{RefCell::new((u64::MAX,String::new()))};
}
fn pref(name:&str)->Option<PathBuf>{
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("WinRust").join(name))
}
pub(super) fn open_almanac()->bool{
    std::env::current_exe().ok().and_then(|p|Command::new(p.with_file_name("almanac.exe")).spawn().ok()).is_some()
}
fn lunar_lines(t:&SYSTEMTIME,cfg:&str,secs:bool,h24:bool)->Option<(String,String)>{
    let (y,m,d)=(i32::from(t.wYear),i32::from(t.wMonth),i32::from(t.wDay));
    if !(1900..=2200).contains(&y){return None}
    let ordinal=|y:i32,m:i32,d:i32|{
        let a=y-i32::from(m<=2);
        365*a+a/4-a/100+a/400+(153*((m+9)%12)+2)/5+d
    };
    let index=(ordinal(y,m,d)-ordinal(1899,12,1)) as usize;
    let data=include_bytes!("../../../calendar/clock.dat");
    let row=|i:usize|std::str::from_utf8(data.get(i*128..i*128+128)?).ok().map(|r|r.trim_end_matches(' ').split('\t').collect::<Vec<_>>());
    let today=row(index)?;
    let next=row(index+1)?;
    let mut lines=cfg.lines();
    let flags=lines.next().unwrap_or("GBST");
    let notice=|r:&[&str]| {
        let mut events=vec![r[3]];
        if flags.contains('G'){events.push(r[4]);}
        if flags.contains('S'){events.push(r[5]);}
        if flags.contains('B') && (r[0].ends_with("十五")||r[0].ends_with("初一")){events.push("拜拜");}
        if flags.contains('T'){events.push(r[2]);}
        events.into_iter().filter(|x|!x.is_empty()).collect::<Vec<_>>().join("、")
    };
    let mut note=notice(&today);
    if note.is_empty() {
        let n=notice(&next);
        if !n.is_empty(){note=format!("明日{n}");}
    }
    if let Some(line) = cfg.lines().nth(3) {
        let key=format!("{y:04}{m:02}{d:02}|");
        if let Some(value)=line.strip_prefix(&key) {note=value.to_owned();}
    }
    let h=t.wHour;
    let mut time=if h24{format!("{h:02}:{:02}",t.wMinute)}else{format!("{}{}:{:02}",if h<12{"上午"}else{"下午"},(h+11)%12+1,t.wMinute)};
    if secs{time.push_str(&format!(":{:02}",t.wSecond));}
    let week="日一二三四五六".chars().nth(t.wDayOfWeek as usize)?;
    let roc=if y>1911{format!("民國{}年",y-1911)}else{format!("民前{}年",1912-y)};
    let render=|s:&str| s.replace("{日期}",&format!("{y}/{m:02}/{d:02}")).replace("{月日}",&format!("{m:02}/{d:02}"))
        .replace("{民國}",&roc).replace("{時間}",&time).replace("{曜}",&week.to_string()).replace("{週}",&format!("週{week}")).replace("{星期}",&format!("星期{week}"))
        .replace("{農曆}",today[0]).replace("{生肖}",today[1]).replace("{節氣}",today[2]).replace("{提醒}",&note)
        .trim().trim_end_matches('·').trim().chars().take(46).collect::<String>();
    let first=render(lines.next().unwrap_or("{日期}({曜}) {時間}"));
    let mut second=render(lines.next().unwrap_or("{農曆}  · {提醒}"));
    if y>2100{second.insert_str(0,"推算 ");}
    Some((first,second))
}
pub(super) unsafe fn clock_texts() -> (String, String) {
    clock_texts_on(false)
}

/// `side`: without the week number, which the side bar shows on a line of its own.
pub(super) unsafe fn clock_texts_on(side: bool) -> (String, String) {
    let (_, h24)=clock_prefs();
    let t=display_now();
    ALMANAC.with_borrow_mut(|(at,cfg)|{
        let now=GetTickCount64()/1000;
        if *at!=now{
            *at=now;
            *cfg=pref("almanac.txt").and_then(|p|std::fs::read_to_string(p).ok()).filter(|s|s.len()<1024).unwrap_or_default();
            if let Some(note)=pref("r5-day.txt").and_then(|p|std::fs::read_to_string(p).ok()).filter(|s|s.len()<512){
                if cfg.is_empty(){*cfg=format!("GBST{}\n{{日期}}({{曜}}) {{時間}}\n{{農曆}}  · {{提醒}}",if h24==Some(false){"H"}else{""});}
                *cfg=format!("{}\n{}",cfg.trim_end(),note.trim());
            }
            SHOW_SECONDS.set(!pref("hide-seconds").is_some_and(|p|p.exists()));
        }
        let secs=SHOW_SECONDS.get();
        let h24=cfg.lines().next().map_or(h24.unwrap_or(true),|s|!s.contains('H'));
        lunar_lines(&t,cfg,secs,h24).unwrap_or_else(||settings::clock_format::render(&t,clock_texts_for(&t,0x0400,h24,secs),side))
    })
}
/// How the user's region counts weeks (Windows' regional format). Monday and four days, as in ISO 8601, when Windows does not say.
pub(super) fn week_rule() -> week::Rule {
    let read = |what: u32, max: i32| {
        let mut b = [0u16; 4];
        let n = unsafe { GetLocaleInfoW(0x0400, what, b.as_mut_ptr(), 4) };
        (n > 0).then(|| b[0] as i32 - '0' as i32).filter(|v| (0..=max).contains(v))
    };
    week::Rule { first_day: read(0x100C, 6).unwrap_or(0), first_week: read(0x100D, 2).unwrap_or(2) } // LOCALE_IFIRSTDAYOFWEEK, LOCALE_IFIRSTWEEKOFYEAR
}

pub(super) fn toggle_seconds(){
    if settings::clock_format::custom_time() && !pref("almanac.txt").is_some_and(|p|p.exists()) && !pref("r5-day.txt").is_some_and(|p|p.exists()) {
        return settings::clock_format::toggle_seconds();
    }
    if let Some(p)=pref("hide-seconds"){
        if SHOW_SECONDS.get(){
            if let Some(dir)=p.parent(){let _=std::fs::create_dir_all(dir);}
            let _=std::fs::write(p,"");
        }else{let _=std::fs::remove_file(p);}
        ALMANAC.with_borrow_mut(|v|v.0=u64::MAX);
        unsafe{repaint_if_changed(BAR.load(Relaxed) as HWND,true)};
    }
}


/// The time and the date as `locale` (an LCID) formats them.
#[cfg(test)]
pub(super) unsafe fn clock_texts_of(locale: u32, seconds: bool) -> (String, String) {
    let mut t: SYSTEMTIME = zeroed();
    GetLocalTime(&mut t);
    clock_texts_for(&t, locale, false, seconds)
}

// Painting and measuring the bars use the same date on every tick, even with seconds on.
thread_local! {
    static CLOCK_DATE: RefCell<Option<((u32, u16, u16, u16), String)>> = const { RefCell::new(None) };
}

pub(super) fn clear_clock_date() { CLOCK_DATE.with_borrow_mut(|last| *last = None); }

/// Time and date of a SYSTEMTIME; `h24` formats the time as HH:mm, whatever the locale's short time looks like.
/// `secs` adds the seconds for either bar style.
pub(super) unsafe fn clock_texts_for(t: &SYSTEMTIME, locale: u32, h24: bool, secs: bool) -> (String, String) {
    let time = if h24 {
        if secs { format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) }
    } else {
        let mut a = [0u16; 40];
        let n = GetTimeFormatW(locale, if secs { 0 } else { 2 }, t, null(), a.as_mut_ptr(), 40).max(1) as usize - 1; // TIME_NOSECONDS
        String::from_utf16_lossy(&a[..n])
    };
    let date = CLOCK_DATE.with_borrow_mut(|last| {
        let key = (locale, t.wYear, t.wMonth, t.wDay);
        if let Some((_, text)) = last.as_ref().filter(|(day, _)| *day == key) {
            return text.clone();
        }
        let mut b = [0u16; 40];
        let m = GetDateFormatW(locale, 1, t, null(), b.as_mut_ptr(), 40); // DATE_SHORTDATE
        if m <= 1 { return String::new(); }
        let text = String::from_utf16_lossy(&b[..m as usize - 1]);
        *last = Some((key, text.clone()));
        text
    });
    (time, date)
}

#[test]
fn clock_date_follows_the_displayed_day_and_locale() {
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    (t.wYear, t.wMonth, t.wDay) = (2026, 12, 31);
    let before = unsafe { clock_texts_for(&t, 0x0409, true, true) };
    (t.wYear, t.wMonth, t.wDay) = (2027, 1, 1);
    let after = unsafe { clock_texts_for(&t, 0x0409, true, true) };
    assert_ne!(before.1, after.1);
    let localized = unsafe { clock_texts_for(&t, 0x0411, false, false) };
    clear_clock_date();
    assert!(CLOCK_DATE.with_borrow(Option::is_none));
    assert_eq!(localized, unsafe { clock_texts_for(&t, 0x0411, false, false) });
}

#[test]
fn seconds_change_time_without_changing_date() {
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    (t.wYear, t.wMonth, t.wDay) = (2026, 1, 2);
    (t.wHour, t.wMinute, t.wSecond) = (9, 8, 7);
    let short = unsafe { clock_texts_for(&t, 0x0409, true, false) };
    let long = unsafe { clock_texts_for(&t, 0x0409, true, true) };
    assert_eq!(short.0, "09:08");
    assert_eq!(long.0, "09:08:07");
    assert_eq!(short.1, long.1);
}

/// %ProgramData%\WinRust\clock-offset.txt: hours from UTC to show instead of the system time zone ("8" = Beijing
/// time); absent or not a whole number from -12 to 14 = the system's local time. clock-24h.txt: "1" = 24-hour HH:mm,
/// "0" = the locale's format; absent = 24-hour when a fixed offset is set, the locale's format otherwise.
pub(super) fn clock_cfg_file(name: &str) -> Option<PathBuf> {
    std::env::var_os("ProgramData").map(|p| PathBuf::from(p).join("WinRust").join(name))
}

pub(super) fn clock_offset_of(s: &str) -> Option<i32> {
    let s = s.trim();
    let s = s.strip_prefix("UTC").or_else(|| s.strip_prefix("GMT")).unwrap_or(s).trim();
    let n: i32 = s.parse().ok()?;
    (-12..=14).contains(&n).then_some(n)
}

/// (fixed UTC offset in hours, forced 24-hour setting), re-read at most once a second so the files can be edited live.
pub(super) fn clock_prefs() -> (Option<i32>, Option<bool>) {
    let sec = unsafe { GetTickCount64() / 1000 };
    CLOCK_CFG.with(|c| {
        let (at, v) = c.get();
        if at == sec {
            return v;
        }
        let read = |name: &str| clock_cfg_file(name).and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let off = clock_offset_of(&read("clock-offset.txt"));
        let h24 = match read("clock-24h.txt").trim().to_ascii_lowercase().as_str() {
            "" => None,
            "0" | "false" | "no" | "off" => Some(false),
            _ => Some(true),
        };
        let v = (off, h24);
        c.set((sec, v));
        v
    })
}

/// The time the bar shows: the system's local time, or UTC shifted by clock-offset.txt when that file sets one.
pub(crate) unsafe fn display_now() -> SYSTEMTIME {
    let (off, _) = clock_prefs();
    let Some(h) = off else {
        let mut t: SYSTEMTIME = zeroed();
        GetLocalTime(&mut t);
        return t;
    };
    let mut utc: SYSTEMTIME = zeroed();
    GetSystemTime(&mut utc);
    let (mut ft, mut shifted) = (zeroed::<FILETIME>(), zeroed::<SYSTEMTIME>());
    if SystemTimeToFileTime(&utc, &mut ft) == 0 {
        return utc;
    }
    let ticks = ((ft.dwHighDateTime as u64) << 32 | ft.dwLowDateTime as u64) as i64 + h as i64 * 3600 * 10_000_000;
    if ticks < 0 {
        return utc;
    }
    ft.dwLowDateTime = ticks as u32;
    ft.dwHighDateTime = (ticks >> 32) as u32;
    if FileTimeToSystemTime(&ft, &mut shifted) == 0 { utc } else { shifted }
}

pub(super) unsafe fn set_overlay(w: HWND, icon: HICON) {
    if IsWindow(w) == 0 { return; }
    let copy = if icon.is_null() { null_mut() } else { CopyIcon(icon) };
    if !icon.is_null() && copy.is_null() { return; }
    OVERLAYS.with_borrow_mut(|icons| {
        if let Some(i) = icons.iter().position(|&(h, _)| h == w) {
            DestroyIcon(icons.remove(i).1);
        }
        if !copy.is_null() {
            if icons.len() >= 512 { DestroyIcon(icons.remove(0).1); }
            icons.push((w, copy));
        }
    });
    let bar = BAR.load(Relaxed) as HWND;
    if !bar.is_null() { InvalidateRect(bar, null(), 0); }
    second::invalidate();
}

/// Discord's unread counts, from its windows' titles: the overlay badge it sets goes to Explorer's taskbar.
pub(super) unsafe fn refresh_discord() {
    let mut now = Vec::new();
    if opt(Opt::NoDiscordCount) == 0 {
        BTNS.with_borrow(|b| for &w in b.iter().flat_map(|b| &b.wins) {
            let title = win_title(w);
            if title.starts_with('(') && discord::is_discord(&exe_of(w)) {
                if let Some(n) = discord::title_count(&title).filter(|&n| n > 0) { now.push((w, n)); }
            }
        });
    }
    if DISCORD.with_borrow(|d| *d != now) {
        DISCORD.set(now);
        InvalidateRect(BAR.load(Relaxed) as HWND, null(), 0);
        second::invalidate();
    }
}

pub(super) fn discord_for(wins: &[HWND]) -> Option<u32> {
    DISCORD.with_borrow(|d| d.iter().filter(|(w, _)| wins.contains(w)).map(|&(_, n)| n).max())
}

pub(super) fn overlay_for(wins: &[HWND]) -> HICON {
    OVERLAYS.with_borrow(|icons| icons.iter().rev().find(|(w, _)| wins.contains(w)).map_or(null_mut(), |&(_, icon)| icon))
}

#[test]
fn almanac_midnight() {
    let mut t: SYSTEMTIME=unsafe{zeroed()};
    t.wYear=2026;t.wMonth=12;t.wDay=21;t.wDayOfWeek=1;t.wSecond=9;
    let lines=lunar_lines(&t,"",true,true).unwrap();
    assert_eq!(lines.0,"2026/12/21(一) 00:00:09");
    assert_eq!(lines.1,"丙午年冬月十三  · 明日冬至");
    t.wDay=22;
    assert_eq!(lunar_lines(&t,"",false,true).unwrap().1,"丙午年冬月十四  · 冬至");
    t.wYear=2026;t.wMonth=5;t.wDay=9;t.wHour=15;
    let cfg="GH\n{民國}{月日} {時間}\n{生肖} {提醒}";
    let pair=lunar_lines(&t,cfg,false,false).unwrap();
    assert_eq!(pair.0,"民國115年05/09 下午3:00");
    assert_eq!(pair.1,"馬 天上聖母聖誕");
    t.wYear=2101;
    assert!(lunar_lines(&t,"",true,true).unwrap().1.starts_with("推算"));
    t.wYear=2201;
    assert!(lunar_lines(&t,"",false,true).is_none());
}
