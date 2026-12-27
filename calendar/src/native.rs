//! Native controls for the Windows dialog resource 901. Coordinates are in 96 DPI units.
#![allow(unsafe_op_in_unsafe_fn, clippy::too_many_arguments)]
use std::{
    cell::RefCell,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub trait Panel {
    fn init(&mut self, u: &mut Ui);
    fn event(&mut self, u: &mut Ui, msg: u32, w: usize, l: isize) -> bool;
}
pub struct Ui {
    pub h: HWND,
    pub dark: bool,
    pub hc: bool,
    pub dpi: i32,
    font: HFONT,
    bold: HFONT,
    brush: HBRUSH,
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            for p in [self.font, self.bold, self.brush] {
                if !p.is_null() {
                    DeleteObject(p);
                }
            }
        }
    }
}
pub fn dialog<T: Panel>(owner: HWND, value: &mut T, dark: bool) -> isize {
    unsafe {
        #[repr(C)]
        #[derive(Default)]
        struct Contrast {
            size: u32,
            flags: u32,
            scheme: *mut u16,
        }
        let mut hc = Contrast {
            size: std::mem::size_of::<Contrast>() as _,
            ..Default::default()
        };
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.size,
            (&mut hc as *mut Contrast).cast(),
            0,
        );
        let contrast = hc.flags & 1 != 0;
        let ui = Ui {
            h: null_mut(),
            dark: dark && !contrast,
            hc: contrast,
            dpi: 96,
            font: null_mut(),
            bold: null_mut(),
            brush: null_mut(),
        };
        let state = RefCell::new((ui, value));
        DialogBoxParamW(
            GetModuleHandleW(null()),
            901usize as _,
            owner,
            Some(proc::<T>),
            &state as *const _ as isize,
        )
    }
}
unsafe extern "system" fn proc<T: Panel>(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if m == WM_INITDIALOG {
        SetWindowLongPtrW(h, GWLP_USERDATA, l);
    }
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const RefCell<(Ui, &mut T)>;
    if ptr.is_null() {
        return 0;
    }
    let Ok(mut state) = (*ptr).try_borrow_mut() else {
        return 0;
    };
    let (u, v) = &mut *state;
    if m == WM_INITDIALOG {
        u.h = h;
        v.init(u);
        return 1;
    }
    if !u.hc
        && matches!(
            m,
            WM_CTLCOLORSTATIC | WM_CTLCOLORDLG | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX
        )
    {
        SetTextColor(w as _, u.fg());
        SetBkColor(w as _, u.bg());
        return u.brush as isize;
    }
    if m == WM_DPICHANGED {
        let r = &*(l as *const RECT);
        SetWindowPos(
            h,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOZORDER,
        );
        u.rescale((w & 65535) as i32);
        return 1;
    }
    if v.event(u, m, w, l) {
        return 1;
    }
    if m == WM_CLOSE || m == WM_COMMAND && w == 2 {
        EndDialog(h, 0);
        return 1;
    }
    0
}
include!("native/controls.rs");
