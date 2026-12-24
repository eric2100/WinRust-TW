# 萬年曆 0.8.8-11
同步公開版 R5.2.1 的 Rust 曆法、提醒和 Win32 對話框。更新通道與版本沿用本專案，保留既有設定。
從根目錄執行 `cargo test --manifest-path calendar/Cargo.toml --locked --release`。安裝程式沿用 `calendar/build.ps1`，產物為 `target/release/almanac.exe`。舊版保留於 legacy/calendar。
