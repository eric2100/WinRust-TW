const TRAY: u32 = WM_APP + 50;
fn copy_text(buf: &mut [u16], text: &str) {
    let n = buf.len() - 1;
    for (c, v) in buf.iter_mut().take(n).zip(text.encode_utf16()) {
        *c = v
    }
}
fn tray(u: &Ui) -> NOTIFYICONDATAW {
    let mut n = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as _,
        hWnd: u.h,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: TRAY,
        hIcon: unsafe { LoadIconW(GetModuleHandleW(null()), 1usize as _) },
        ..Default::default()
    };
    copy_text(&mut n.szTip, "西螺天云宮萬年曆");
    n
}
fn balloon(u: &Ui, text: &str) {
    let mut n = tray(u);
    n.uFlags = NIF_INFO;
    copy_text(&mut n.szInfoTitle, "西螺天云宮萬年曆");
    copy_text(&mut n.szInfo, text);
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &n);
    }
}
fn show(u: &Ui) {
    unsafe {
        ShowWindow(u.h, SW_RESTORE);
        SetForegroundWindow(u.h);
    }
}
struct Alarm {
    msg: String,
    snooze: bool,
    open: bool,
}
impl Panel for Alarm {
    fn init(&mut self, u: &mut Ui) {
        u.frame("西螺天云宮萬年曆提醒", 486, 262);
        u.title(9, "祭拜提醒", [20, 12, 440, 36]);
        text_area(u, 10, [20, 52, 446, 128], &self.msg);
        u.btn(11, "查看月曆", [20, 196, 138, 46]);
        u.btn(12, "10 分鐘後提醒", [166, 196, 162, 46]);
        u.btn(2, "關閉", [336, 196, 130, 46]);
        unsafe {
            let mut r = RECT::default();
            let mut a = RECT::default();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut a as *mut RECT).cast(), 0);
            GetWindowRect(u.h, &mut r);
            SetWindowPos(
                u.h,
                HWND_TOPMOST,
                a.right - r.right + r.left - 16,
                a.bottom - r.bottom + r.top - 16,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    fn event(&mut self, u: &mut Ui, m: u32, w: usize, _: isize) -> bool {
        match command(m, w) {
            11 => self.open = true,
            12 => self.snooze = true,
            _ => return false,
        }
        u.close(true);
        true
    }
}
