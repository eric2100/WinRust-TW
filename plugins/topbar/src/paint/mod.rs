//! topbar: drawing the bar.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

pub(super) unsafe fn calendar_clock(dc:HDC, cb:RECT, fonts:[HFONT;3], tm:&str, dt:&str) {
    let [normal,small,bold]=fonts;
    let mid=(cb.top+cb.bottom)/2;
    let ink=pal().text;
    let muted=mix(pal().dim,ink,0.52);
    let accent=if (ink & 255)>128 {0x0098daef}else{0x0037659b};
    let (date,time)=tm.rsplit_once(' ').filter(|(_,x)|x.contains(':')).unwrap_or(("",tm));
    let (major,seconds)=if time.matches(':').count()==2 {time.split_at(time.rfind(':').unwrap_or(time.len()))}else{(time,"")};
    let (lunar,event)=dt.split_once('·').unwrap_or((dt,""));
    let decoration=if event.is_empty(){String::new()}else{format!("·{event}")};
    for (y,parts) in [(cb.top,[(date,normal,ink),(major,bold,ink),(seconds,normal,muted)]),(mid,[(lunar,small,muted),(decoration.as_str(),small,accent),("",small,ink)])]{
        let widths=parts.map(|(s,f,_)|text_size(dc,f,s).0);
        let gap=if y==cb.top && !date.is_empty(){sc(6)}else{0};
        let mut left=cb.left+((cb.right-cb.left-widths.iter().sum::<i32>()-gap)/2).max(0);
        for (i,(s,f,c)) in parts.into_iter().enumerate(){
            if !s.is_empty() && left<cb.right {
                SelectObject(dc,f);
                text(dc,s,RECT{left,top:y,right:cb.right,bottom:y+mid-cb.top},c,DT_LEFT);
            }
            left+=widths[i]+if i==0{gap}else{0};
        }
    }
}

pub(crate) mod atmosphere;
mod caelestia;
mod caelestia_bar;
mod app_logo;
pub(crate) mod caelestia_text;
pub(crate) mod symbols;
pub(crate) use caelestia::{secondary, symbol, symbol_px, window_label, STATUS_SLOT};
pub(crate) use winrust_common::style::caelestia_ini::setting;
mod bar;
mod gaps;
mod frosted;
mod icons;
mod logo;
mod scaled;
mod scope;
mod side_clock;
mod side_clock_rot;
pub(crate) mod start_icon;
mod strip;
mod surface;
mod vertical;
mod win7;
#[cfg(test)]
mod paint_tests;

thread_local! {
    // the running-app mark's own colour per app, by exe path (lower case): "path\tRRGGBB" lines
    pub(super) static MARK_COLORS: RefCell<Option<HashMap<String, u32>>> = const { RefCell::new(None) };
    pub(super) static BG: Cell<(HDC, HBITMAP, u64)> = const { Cell::new((null_mut(), null_mut(), 0)) }; // cached background layer and its key
    static FRAME: Cell<surface::FrameBuf> = const { Cell::new(surface::FrameBuf::EMPTY) }; // reusable offscreen back buffer
}

pub(crate) use bar::{paint, row as bar_row};
pub(crate) use vertical::side_button_bg;
pub(crate) use icons::{
    CHARGING, SAVER, app_mark, app_pill, battery_color, battery_level, battery_moves, bolt, clear_exe_icons, fill, icon_of, mark_colors, set_mark_color,
    task_icon, text, tray_attention,
};
pub(crate) use logo::{StartLogoStyle, glyph_px, start_logo};
pub(crate) use scaled::text_scaled;
pub(crate) use side_clock::{NARROW_PAD_X, paint_vert_clock, side_clock_rect, vert_clock_h};
pub(crate) use strip::{draw_widgets, invalidate_widgets};
pub(crate) use atmosphere::sync_opaque_maximized;
pub(crate) use surface::{
    FrameBuf, back_buffer, bar_alpha, bar_alpha_for, bar_background, bar_btn_inset, bar_btn_rad,
    bar_compact_icon, bar_fonts, bar_label_pad, bar_mark_gap, composite_pixel, frame_buffer, key_of, layer, present, take_background,
};
pub(crate) use win7::win7_layer;
#[cfg(test)]
pub(crate) use icons::parse_mark_colors;
#[cfg(test)]
pub(crate) use surface::bar_fonts_key;
#[cfg(test)]
pub(crate) use surface::background;
