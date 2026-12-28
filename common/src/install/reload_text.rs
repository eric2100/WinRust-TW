use crate::t;

pub fn reload_label() -> &'static str {
    t!("Перезапускать WinRust после обновления", "Restart WinRust after updates",
        ar: "إعادة تشغيل WinRust تلقائيًا بعد التحديث", ja: "更新後に WinRust を自動で再起動",
        pt: "Reiniciar o WinRust após atualizar", zh: "更新后自动重启 WinRust", cs: "Po aktualizaci restartovat WinRust",
        es: "Reiniciar WinRust tras actualizar", de: "WinRust nach Updates neu starten", fr: "Redémarrer WinRust après la mise à jour",
        tr: "Güncellemeden sonra WinRust’ı yeniden başlat", tw: "更新後自動重啟 WinRust", ko: "업데이트 후 WinRust 자동 재시작",
        uk: "Перезапускати WinRust після оновлення", pl: "Uruchom WinRust ponownie po aktualizacji")
}

pub fn reload_hint() -> &'static str {
    t!("Перезапускает без запроса только свободные панель задач, поиск и календарь. Компьютер не перезагружается.",
        "Silently restarts the taskbar, search launcher and calendar when idle. Your PC stays on.",
        ar: "يُعيد تشغيل شريط المهام والبحث والتقويم في الخلفية عند الخمول دون إعادة تشغيل الكمبيوتر.",
        ja: "未使用のタスクバー、検索ランチャー、カレンダーだけを自動で再起動します。PC は再起動しません。",
        pt: "Reinicia em segundo plano a barra de tarefas, a pesquisa e o calendário quando ociosos. O PC continua ligado.",
        zh: "只在空闲时重启任务栏、搜索窗口和日历，不会重启电脑。",
        cs: "Na pozadí restartuje nečinný hlavní panel, vyhledávání a kalendář. Počítač se nerestartuje.",
        es: "Reinicia en segundo plano la barra de tareas, el buscador y el calendario si no están en uso. El equipo sigue encendido.",
        de: "Startet Taskleiste, Suche und Kalender bei Inaktivität im Hintergrund neu. Der PC bleibt an.",
        fr: "Redémarre en arrière-plan la barre des tâches, la recherche et le calendrier inutilisés. Le PC reste allumé.",
        tr: "Boştaki görev çubuğu, arama ve takvim arka planda yeniden başlar. Bilgisayarınız açık kalır.",
        tw: "只在閒置時重新載入工作列、搜尋視窗和萬年曆，不會重新啟動電腦。",
        ko: "사용하지 않는 작업 표시줄, 검색 창, 달력만 백그라운드에서 다시 시작합니다. PC는 다시 시작하지 않습니다.",
        uk: "У фоновому режимі перезапускає вільні панель завдань, пошук і календар. Комп’ютер залишається ввімкненим.",
        pl: "W tle uruchamia ponownie nieużywany pasek zadań, wyszukiwarkę i kalendarz. Komputer pozostaje włączony.")
}
