// rust-explorer [path] [--new-window] — file manager window (Explorer replacement).
// Virtual list (LVS_OWNERDATA, only visible rows are asked for text/icon), system icons, tabs,
// IFileOperation (recycle bin / undo / elevation prompts), real shell context menu with submenus, OLE drag and drop.
// Keys: Enter open, Backspace up, F2 rename, Del / Ctrl+D recycle, Ctrl+Z undo, Ctrl+Y redo, Ctrl+C/X/V copy/cut/paste,
// Ctrl+N new folder, Ctrl+T new tab, Ctrl+W close tab/window, Ctrl+Tab / Ctrl+Shift+Tab / Ctrl+1..9 switch tabs, Ctrl+M thumbnails, Ctrl+L/F4 address bar,
// Ctrl+F or "? terms" in the bar = instant search through the rs service, right click / Menu key = shell context menu.
// Look: topbar's palette, painted tabs / toolbar / address pill and status line (src/ui.rs), dark title bar and list.
// Clipboard is the system one (Ctrl+C/X/V interoperate with Explorer). Also: Alt+Left/Right back/forward, Alt+Up up,
// Alt+Enter properties, F5 refresh, Ctrl+H hidden files, click a column header to sort, right click on empty space = folder menu,
// middle click on a folder = open it in a new tab. Like Explorer: Ctrl+wheel steps the thumbnail size (below the smallest:
// details), Ctrl+Shift+1..4 / 6 pick a thumbnail size / details (on the desktop: Ctrl+wheel and Ctrl+Shift+2..4 set the icon size).
// F3 search, Alt+D address bar, Shift+drag moves. Drag a tab along the bar to reorder tabs, drag it out of the bar to open that folder in a new window.
// shortcuts: std::fs listing (not FindFirstFileEx large fetch), icons are extension-based (exe/lnk/ico/url/scr
// per file) and synchronous (thumbnails: four background threads, 96px, no disk cache), internal copy/cut clipboard, silent rename errors,
// search blocks the UI while it waits for the service (no async), the service pipe is admin-only so run as admin,
// drops always land in the current folder (not on a folder row), tabs remember only the folder (no selection/scroll).
// upgrade: each of those one at a time; then register as the folder-open handler.
// rust-explorer --desktop  - the desktop for rs-shell: borderless bottom-most color-keyed window with the Desktop folders
//   (user + public) as big icons over the wallpaper it paints itself (without explorer nothing else does): reads the BMP
//   that rs-shell converts into %LOCALAPPDATA%\rs-shell\wallpaper.bmp, "fill" style, scaled once at start.
//   shortcuts: wallpaper is loaded once (changing it needs a restart), icon labels are always white, no background menu /
//   drag-to-position / auto-arrange, items from the public desktop can't be renamed.
#![windows_subsystem = "windows"]
use std::{cell::RefCell, env, fs, os::windows::fs::MetadataExt, path::{Path, PathBuf}, ptr, sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}};
use winrust_common::{t, tr, trf, THIS_PC, is_this_pc_address};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::{ClientToScreen, GetStockObject, InvalidateRect, ScreenToClient}, System::LibraryLoader::GetModuleHandleW, UI::{Controls::*, HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::{GetCapture, GetFocus, GetKeyState, IsWindowEnabled, ReleaseCapture, SetCapture, SetFocus}, Shell::*, WindowsAndMessaging::*}};
mod everything;
mod handlers;
use handlers::*;
mod zipx; // our own ZIP engine (deflate, inflate, container)
mod jobs; // our own copier, ZIP packer, ZIP/7z unpacker (background, progress in the status line)
mod in_use; mod exact; // exact: files whose name an ordinary path cannot say
mod progress; // the Windows 11 style file-operation dialog: percentage, speed, remaining time, Pause / Resume and Cancel
mod shellwin; // registers the window as a shell window: "Show in folder" from other apps selects the file
mod classic; // the desktop hands Explorer's own folder windows (explorer.exe /select) over to us (#342)
mod menu; // the folder's own menu, painted in our colours
mod item_tip; // full-filename and metadata hover tooltip for list items
mod preview; // the picture next to the pointer over pictures and videos
mod availability; // "Availability status" column of cloud files (Cloud Files API placeholders)
mod sort_extra; // extra sort options: Date created and Length (#4993)
mod copy_conflicts;
mod task_dialog; mod checksum; // "SHA-256 checksum" of a file, compared with the one on the clipboard
mod power; // the desktop's Alt+F4: shut down, restart, sleep, sign out
mod ui; // the look: palette, painted tabs / toolbar / address pill / status line, dark theme
mod pins; mod jump_list; mod labels; mod start_pins; // jump_list: the pins in the taskbar's menu (#3238); labels: colour labels of folders, the "Favorites" of the left pane (#2191); start_pins: WinRust Start pins shared with topbar
mod explorer_pins; // Windows Explorer's pinned Quick access folders, imported on first run (#1109)
mod recycle; // rust-explorer --bin: the Recycle Bin window (restore, delete, empty) without Explorer
mod desk_arrow; mod desk_icons; // high-DPI shell icons (SHIL_EXTRALARGE / SHIL_JUMBO) and drag ghost bitmaps; also the shortcut arrow
mod desk_alpha; // unified 32-bit ARGB dirty-rect desktop compositor (live wallpapers + static)
mod desk_thumbs; // desktop file thumbnails loaded in the background (#1109)
mod desk_metrics; // icon / cell / label numbers for the desktop size presets (pure, tested without Windows)
mod places;
mod slideshow; // Windows' desktop slideshow, moved on while Explorer is not there to do it (#1934)
mod desktop; mod desk_sys; mod fences; // desktop system rows + desktop fences
mod newfile; // "New" submenu: registry ShellNew file types with their icons, plus "New file type…"
mod layouts; // desktop icon history, manual checkpoints and undo restore
mod listing;
mod date_format; mod title_path;
mod actions; mod ask_delete; mod icons_only; mod hide_ext; mod batch_rename; // the question before the Recycle Bin (#1931); Rename: the name box on one item, a window for several
mod undo; // Ctrl+Z / Ctrl+Y: undo and redo file operations made through this window
mod context_menus;
mod openwith; // "Open with…": Windows' picker, else our own list of the file type's programs (#667)
mod appchooser; // the "Choose an app" window of "Open with…": every app that can open the file, a search field, "Browse…" last
mod drop_effect;
mod startup; mod navigate; mod home;
use home::{HOME, home_label, is_home, is_home_address};
mod rowicons; mod thumbicons; // the icons of the file list and thumbnail placeholders, read in the background
mod shell_badges; // registered shell icon overlays (cloud sync, version control) on file and folder icons
mod details; // the details pane on the right of the list (icon, name, type / size / location / date, Properties)
mod finding;
mod edits;
mod clipboard_file;
mod clipcue; // the cue on files waiting on the clipboard: cut = dimmed icon, copy = outline (#681)
mod share; mod goto; mod ownstyle; // ownstyle: the file manager's own theme (#1426)
mod thumbq; // which picture is made next: the rows on screen first
mod viewmode; mod selmenu; mod compact; // compact (#1786): "Decrease space between items", spacing numbers, pure and tested
mod text_size;
mod folder_dates; mod folders; mod shellbags; // each folder's sort order, view, visits, and Windows Explorer ShellBags fallback
mod wm; mod runtime_guard; // custom: crash breadcrumbs and a message pump that survives GetMessageW errors
use wm::{WM_DESKCHANGED, WM_DESTHUMB, WM_DIRSIZE, WM_GO, WM_JOB, WM_LABEL_FULL, WM_LOOK, WM_NAV, WM_NET, WM_PICTURE, WM_RENAMED, WM_RETRY, WM_SEARCH, WM_SELECT, WM_TAB, WM_TAB_DRAG, WM_TAB_DRAG_LEAVE, WM_TAB_MOVE, WM_THUMB, WM_THUMB_ICON};
use places::*;
use desktop::*; use desk_sys::*;
use listing::*;
use actions::*;
use undo::*;
use context_menus::*;
use startup::*;
pub(crate) use navigate::*;
use rowicons::*;
use finding::*;
use edits::*;

mod state;
use state::*;
use state::CLR_NONE; // explicit: the UI globals also export a CLR_NONE
/// Wallpaper for the desktop window.
mod wall;
mod message_loop;
mod wndproc;
use wndproc::proc;
mod main_helpers;
use main_helpers::*;
#[cfg(test)]
mod main_tests;

/// Shell integration through COM (windows crate): file operations, context menu, drag and drop.
mod sh;

/// The desktop's own logic: icons stay where the user puts them (positions saved per name), dropping one onto a folder
/// icon moves it into the folder, and a host window for Wallpaper Engine (it draws behind the icons).
mod desk;

include!("startup/launch.rs");
