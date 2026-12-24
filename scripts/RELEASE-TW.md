# WinRust-TW 發行流程

從 0.8.8-12 起，此分支使用自己的 Ed25519 公鑰。主程式下載來源為 https://github.com/eric2100/WinRust-TW/releases 。官方模組商店維持原設定。主程式的簽章與萬年曆的 RSA 簽章分開管理，請保留萬年曆歷史通道識別碼。

1. 使用 Windows x64 和 PowerShell 7，更新根目錄與 calendar 的版本、鎖定檔及 calendar.rc。以同一個提交重新編譯所有元件及 plugin-launcher，使用 --locked 與 --remap-path-prefix 覆蓋個人目錄、Cargo 快取、原始碼及建置目錄。核對 payload.txt 中所有檔案已內嵌。
2. 從發行用 Windows 帳戶執行下列命令。Artifacts 指向含 winrust-sign.exe 及 plugin-launcher.exe 的 release 目錄，Destination 使用新的暫存目錄。主程式簽章金鑰由 Windows DPAPI 保護，僅能在擁有金鑰的帳戶解密。未持有原金鑰時請停止發行，另建分支必須取得使用者重新安裝的同意。

       ./scripts/stage-tw.ps1 -Artifacts ./target/release -Destination ../tw-artifacts

3. 檢查簽章測試結果。該測試模擬下載，驗證替換成功、拒絕錯誤簽章及內容異動。另跑安裝程式、萬年曆與檔案總管測試，完成隱私檢查、ZIP 與 SHA256.txt。
4. 向 eric2100/WinRust-TW 建立同一提交的 v版本號標籤與草稿。只附上 WinRust.exe、manifest.txt、manifest.sig、TianYunGong-Calendar-版本號.exe、對應的 .exe.sig、ZIP 及 SHA256.txt。逐一核對 GitHub 資產雜湊後再設為 Latest。不要上傳金鑰、設定、備份或測試紀錄。
5. 免登入重新下載最新的清單、簽章及安裝包，使用 TW_RELEASE 指向下載目錄再執行 cargo test --release --locked -p plugin-launcher --test update_engine tw_signed_release_roundtrip -- --ignored 。另測試萬年曆 public_release_signature。若發行有誤，暫停自動更新並以較高修訂號修正，已安裝的版本會拒絕降版。
