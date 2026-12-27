fn lunar_lines(t:&SYSTEMTIME,cfg:&str,secs:bool,h24:bool)->Option<(String,String)>{
    let (y,m,d)=(i32::from(t.wYear),i32::from(t.wMonth),i32::from(t.wDay));
    if !(1900..=2200).contains(&y){return None}
    let ordinal=|y:i32,m:i32,d:i32|{
        let a=y-i32::from(m<=2);
        365*a+a/4-a/100+a/400+(153*((m+9)%12)+2)/5+d
    };
    let index=(ordinal(y,m,d)-ordinal(1899,12,1)) as usize;
    let data=include_bytes!("../../../../calendar/clock.dat");
    let row=|i:usize|std::str::from_utf8(data.get(i*128..i*128+128)?).ok().map(|r|r.trim_end_matches(' ').split('\t').collect::<Vec<_>>());
    let today=row(index)?;
    let next=row(index+1)?;
    let normalized;
    let cfg = if cfg.contains("{1") || cfg.contains("{2") || cfg.contains("{中") {
        normalized = cfg.replace("{12時}", "{時間}").replace("{24時}", "{時間}")
            .replace("{12EN}", "{時間}").replace("{中文時間}", "{時間}");
        &normalized
    } else { cfg };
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
        .replace("{民國}",&roc).replace("{時間}",&time)
.replace("{曜}",&week.to_string()).replace("{週}",&format!("週{week}")).replace("{星期}",&format!("星期{week}"))
        .replace("{農曆}",today[0]).replace("{生肖}",today[1]).replace("{節氣}",today[2]).replace("{提醒}",&note)
        .trim().trim_end_matches('·').trim().chars().take(46).collect::<String>();
    let first=render(lines.next().unwrap_or("{日期}({曜}) {時間}"));
    let mut second=render(lines.next().unwrap_or("{農曆}  · {提醒}"));
    if y>2100{second.insert_str(0,"推算 ");}
    Some((first,second))
}
