use std::{fs,io::{self,Write},path::{Path,PathBuf},collections::BTreeMap};
use sha2::{Digest,Sha256};
use base64::{Engine,engine::general_purpose::STANDARD};
use super::{Panel,Ui,command,root};

const FIXED:&[&str]=&["bar-clock.txt","WinRust/calendar-WinRust-R5-Private-daily","WinRust/calendar-WinRust-R5-Private-time","WinRust/calendar-WinRust-R5-Private-install","WinRust/almanac.txt","WinRust/hide-seconds","WinRust/r5-prefs","WinRust/r5-birthdays.tsv","WinRust/first-layer.txt","WinRust/context-menu.txt","WinRust/rust-explorer-pins.txt","WinRust/search-scope.txt","WinRust/search-pins.txt","WinRust/search-exclude.txt","rust-explorer/desktop-icons.txt","rust-explorer/sort.txt","rust-explorer/folders.txt"];
fn allowed(s:&str)->bool {
    FIXED.contains(&s) || (s.starts_with("topbar-") && s.ends_with(".txt") && !matches!(s,"topbar-usage.txt"|"topbar-recent.txt") && s.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b)))
}
type Data=BTreeMap<String,Option<String>>;
fn invalid()->io::Error {io::ErrorKind::InvalidData.into()}
fn collect(dir:&Path)->io::Result<Data>{
    let mut keys=FIXED.iter().map(|s|s.to_string()).collect::<Vec<_>>();
    for e in fs::read_dir(dir)? {
        let k=e?.file_name().to_string_lossy().into_owned();
        if allowed(&k){keys.push(k)}
    }
    keys.extend(["topbar-pin-order.txt","topbar-tray.txt","topbar-side.txt"].map(String::from));
    let mut map=Data::new();
    for key in keys{
        let p=dir.join(&key);
        let val=match fs::metadata(&p){
            Ok(m) if m.is_file() && m.len()<=4_194_304=>Some(STANDARD.encode(fs::read(p)?)),
            Err(e) if e.kind()==io::ErrorKind::NotFound=>None,
            _=>return Err(invalid()),
        };
        map.insert(key,val);
    }
    Ok(map)
}
fn write_new(p:&Path,data:&[u8])->io::Result<()>{
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(p)?;
    f.write_all(data)?;
    f.sync_all()
}
fn backup(dir:&Path)->io::Result<PathBuf>{
    let body=serde_json::to_string(&collect(dir)?)?;
    if body.len()>32_000_000{return Err(invalid())}
    let bytes=format!("WR8 {:x}\n{}",Sha256::digest(body.as_bytes()),body);
    let folder=dir.join("WinRust/Backups");
    fs::create_dir_all(&folder)?;
    let p=folder.join(format!("WinRust-{}.wrsettings",chrono::Local::now().format("%Y%m%d-%H%M%S-%9f")));
    write_new(&p,bytes.as_bytes())?;
    Ok(p)
}
fn apply(dir:&Path,data:&Data)->io::Result<()>{
    for (k,v) in data{
        let dst=dir.join(k);
        if let Some(txt)=v{
            let bytes=STANDARD.decode(txt).map_err(|_|invalid())?;
            if fs::read(&dst).ok().as_ref()==Some(&bytes){continue}
            fs::create_dir_all(dst.parent().ok_or_else(invalid)?)?;
            let tmp=dst.with_extension(format!("wr-{}.tmp",std::process::id()));
            write_new(&tmp,&bytes)?;
            if let Err(e)=fs::rename(&tmp,&dst){let _=fs::remove_file(tmp);return Err(e)}
        }else if dst.is_file(){fs::remove_file(dst)?}
    }
    Ok(())
}
fn restore(dir:&Path,p:&Path)->io::Result<()>{
    if fs::metadata(p)?.len()>32_000_100{return Err(invalid())}
    let input=fs::read_to_string(p)?;
    let (hdr,body)=input.split_once('\n').ok_or_else(invalid)?;
    if hdr!=format!("WR8 {:x}",Sha256::digest(body.as_bytes())){return Err(invalid())}
    let data:Data=serde_json::from_str(body)?;
    for (k,v) in &data{
        if !allowed(k)||v.as_ref().is_some_and(|s|STANDARD.decode(s).map_or(true,|b|b.len()>4_194_304)){return Err(invalid())}
    }
    let mut old=collect(dir)?;
    for k in data.keys(){old.entry(k.clone()).or_default();}
    backup(dir)?;
    if let Err(e)=apply(dir,&data){apply(dir,&old)?;return Err(e)}
    Ok(())
}
pub(super) struct Settings;
impl Panel for Settings{
    fn init(&mut self,u:&mut Ui){
        u.frame("流浪翰自製版｜版本與設定備份",690,445);
        u.title(7,concat!("流浪翰自製版  ",env!("CARGO_PKG_VERSION")),[24,16,640,38]);
        u.label(8,"本版更新　同步官方 883b2a7，改善分頁選取、資料夾排序及工作列釘選。",[24,62,650,34]);
        u.label(9,"上一版 0.8.8-7　加入桌面工作區避讓及時鐘格式保護。",[24,98,640,32]);
        u.title(10,"設定備份與還原",[24,144,610,36]);
        u.label(11,"包含桌面排列、工作列偏好、釘選順序、自訂右鍵及萬年曆設定。",[24,186,640,32]);
        u.label(12,"備份檔路徑（可貼上其他備份檔的完整路徑）",[24,224,635,30]);
        let last=fs::read_dir(root().join("Backups")).ok().into_iter().flatten().flatten().map(|e|e.path()).filter(|p|p.extension().is_some_and(|e|e=="wrsettings")).max().unwrap_or_default();
        u.edit(13,&last.to_string_lossy(),[24,258,638,36],2048);
        for (id,s,x) in [(14,"立即備份",24),(15,"匯出到桌面",186),(16,"還原設定",348),(2,"關閉",510)]{u.btn(id,s,[x,313,152,48]);}
        u.label(17,"還原前會自動備份。只使用自己建立的檔案，不含程式及捷徑本體。",[24,378,644,40]);
    }
    fn event(&mut self,u:&mut Ui,m:u32,w:usize,_:isize)->bool{
        let id=command(m,w);
        if !(14..=16).contains(&id){return false}
        let Some(dir)=root().parent() else{return true};
        let result=(||->io::Result<()>{
            if id==16{
                if u.yes("確認覆蓋設定？請只還原自己建立的備份。自訂程式路徑也會一併還原。"){
                    restore(dir,Path::new(u.text(13).trim_matches('"')))?;
                    u.info("設定已還原。請重新登入 Windows 套用工作列和桌面設定。");
                    u.close(true);
                }
            }else{
                let mut p=backup(dir)?;
                if id==15{
                    let desktop=PathBuf::from(std::env::var_os("USERPROFILE").ok_or_else(invalid)?).join("Desktop");
                    let dest=desktop.join(p.file_name().ok_or_else(invalid)?);
                    write_new(&dest,&fs::read(&p)?)?;
                    p=dest;
                }
                u.set(13,&p.to_string_lossy());
                u.info("備份完成，檔案位置已顯示在路徑欄。");
            }
            Ok(())
        })();
        if let Err(e)=result{u.info(&format!("操作未完成，請確認檔案與存取權限。{e}"))}
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_preferences_round_trip() {
        let dir=std::env::temp_dir().join(format!("wr-settings-{}-{}",std::process::id(),chrono::Utc::now().timestamp_nanos_opt().unwrap()));
        fs::create_dir_all(dir.join("WinRust")).unwrap();
        let file=dir.join("WinRust/almanac.txt");
        fs::write(&file,b"GBST").unwrap();
        let clock=dir.join("bar-clock.txt");
        fs::write(&clock,[1,24,0,1]).unwrap();
        let settings = ["search-scope.txt","search-exclude.txt","search-pins.txt","first-layer.txt","context-menu.txt"]
            .map(|file|dir.join("WinRust").join(file));
        for (i, path) in settings.iter().enumerate() { fs::write(path,[i as u8]).unwrap(); }
        let snapshot=backup(&dir).unwrap();
        for path in &settings { fs::write(path,b"edited").unwrap(); }
        fs::write(&clock,[1,12,0,0]).unwrap();
        fs::write(&file,b"HGBST").unwrap();
        restore(&dir,&snapshot).unwrap();
        assert_eq!(fs::read(&clock).unwrap(),[1,24,0,1]);
        assert_eq!(fs::read(&file).unwrap(),b"GBST");
        for (i, path) in settings.iter().enumerate() {
            assert_eq!(fs::read(path).unwrap(),[i as u8], "preference {i}");
        }
        let mut bad=fs::read(&snapshot).unwrap();
        bad[0]^=1;
        fs::write(&snapshot,bad).unwrap();
        assert!(restore(&dir,&snapshot).is_err());
        assert_eq!(fs::read(&file).unwrap(),b"GBST");
        assert!(!allowed("../bad"));
        assert!(!allowed("topbar-../bad.txt"));
        assert!(!allowed("WinRust/bad.exe"));
        assert!(allowed("WinRust/first-layer.txt"));
        assert!(allowed("WinRust/context-menu.txt"));
        assert!(!allowed("WinRust/../context-menu.txt"));
        assert!(allowed("bar-clock.txt"));
        for key in ["calendar-WinRust-R5-Private-daily","calendar-WinRust-R5-Private-time","calendar-WinRust-R5-Private-install"] {
            assert!(allowed(&format!("WinRust/{key}")), "{key}");
        }
        assert!(allowed("rust-explorer/desktop-icons.txt"));
        assert!(allowed("topbar-pin-order.txt"));
        fs::remove_dir_all(dir).unwrap();
    }
}
