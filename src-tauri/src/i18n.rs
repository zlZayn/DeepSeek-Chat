use serde::Serialize;

use crate::language::Language;

/// Single source of UI copy for the tray, title bar, and settings window.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Labels {
    pub app_title: &'static str,
    pub group_general: &'static str,
    pub group_advanced: &'static str,
    pub shortcut: &'static str,
    pub shortcut_unset: &'static str,
    pub shortcut_recording: &'static str,
    pub shortcut_invalid: &'static str,
    pub shortcut_taken: &'static str,
    pub shortcut_unsupported: &'static str,
    pub clear: &'static str,
    pub autostart: &'static str,
    pub language: &'static str,
    pub target_url: &'static str,
    pub url_reset: &'static str,
    pub url_invalid: &'static str,
    pub download_dir: &'static str,
    pub download_dir_reset: &'static str,
    pub download_dir_choose: &'static str,
    pub download_dir_invalid: &'static str,
    pub restore: &'static str,
    pub restored: &'static str,
    pub save_failed: &'static str,
    pub close: &'static str,
    pub hide_window: &'static str,
    pub open_window: &'static str,
    pub settings: &'static str,
    pub settings_menu: &'static str,
    pub quit: &'static str,
    pub pin_on: &'static str,
    pub pin_off: &'static str,
    pub always_on_top: &'static str,
    pub minimize: &'static str,
    pub maximize: &'static str,
    pub restore_down: &'static str,
}

const ZH: Labels = Labels {
    app_title: "设置",
    group_general: "通用",
    group_advanced: "高级",
    shortcut: "全局快捷键",
    shortcut_unset: "未设置",
    shortcut_recording: "按下快捷键…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "需搭配 Command、Option、Ctrl 或 Shift"
    } else {
        "需搭配 Ctrl、Alt 或 Shift"
    },
    shortcut_taken: "快捷键已被占用",
    shortcut_unsupported: "不支持该按键",
    clear: "清除",
    autostart: "开机自启",
    language: "界面语言",
    target_url: "目标网址",
    url_reset: "恢复默认网址",
    url_invalid: "请输入有效网址",
    download_dir: "下载位置",
    download_dir_reset: "恢复默认下载位置",
    download_dir_choose: "选择文件夹",
    download_dir_invalid: "路径无效或不可写",
    restore: "恢复默认",
    restored: "已恢复默认设置",
    save_failed: "保存失败",
    close: "关闭",
    hide_window: "隐藏窗口",
    open_window: "打开窗口",
    settings: "设置",
    settings_menu: "设置…",
    quit: "退出",
    pin_on: "取消置顶",
    pin_off: "置顶",
    always_on_top: "始终置顶",
    minimize: "最小化",
    maximize: "最大化",
    restore_down: "向下还原",
};

const ZH_TW: Labels = Labels {
    app_title: "設定",
    group_general: "一般",
    group_advanced: "進階",
    shortcut: "全域快速鍵",
    shortcut_unset: "未設定",
    shortcut_recording: "請按下快速鍵…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "需搭配 Command、Option、Ctrl 或 Shift"
    } else {
        "需搭配 Ctrl、Alt 或 Shift"
    },
    shortcut_taken: "快速鍵已被使用",
    shortcut_unsupported: "不支援此按鍵",
    clear: "清除",
    autostart: "登入時自動啟動",
    language: "介面語言",
    target_url: "目標網址",
    url_reset: "重設為預設網址",
    url_invalid: "請輸入有效的網址",
    download_dir: "下載位置",
    download_dir_reset: "重設為預設下載位置",
    download_dir_choose: "選擇資料夾",
    download_dir_invalid: "路徑無效或無法寫入",
    restore: "還原預設值",
    restored: "已還原預設設定",
    save_failed: "儲存失敗",
    close: "關閉",
    hide_window: "隱藏視窗",
    open_window: "開啟視窗",
    settings: "設定",
    settings_menu: "設定…",
    quit: "結束",
    pin_on: "取消置頂",
    pin_off: "置頂",
    always_on_top: "最上層顯示",
    minimize: "最小化",
    maximize: "最大化",
    restore_down: "向下還原",
};

const ZH_HK: Labels = Labels {
    app_title: "設定",
    group_general: "一般",
    group_advanced: "進階",
    shortcut: "全域快捷鍵",
    shortcut_unset: "未設定",
    shortcut_recording: "請按下快捷鍵…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "需搭配 Command、Option、Ctrl 或 Shift"
    } else {
        "需搭配 Ctrl、Alt 或 Shift"
    },
    shortcut_taken: "快捷鍵已被使用",
    shortcut_unsupported: "不支援此按鍵",
    clear: "清除",
    autostart: "登入時自動啟動",
    language: "介面語言",
    target_url: "目標網址",
    url_reset: "重設為預設網址",
    url_invalid: "請輸入有效的網址",
    download_dir: "下載位置",
    download_dir_reset: "重設為預設下載位置",
    download_dir_choose: "選擇資料夾",
    download_dir_invalid: "路徑無效或無法寫入",
    restore: "還原預設值",
    restored: "已還原預設設定",
    save_failed: "儲存失敗",
    close: "關閉",
    hide_window: "隱藏視窗",
    open_window: "開啟視窗",
    settings: "設定",
    settings_menu: "設定…",
    quit: "結束",
    pin_on: "取消置頂",
    pin_off: "置頂",
    always_on_top: "最上層顯示",
    minimize: "最小化",
    maximize: "最大化",
    restore_down: "向下還原",
};

const EN: Labels = Labels {
    app_title: "Settings",
    group_general: "General",
    group_advanced: "Advanced",
    shortcut: "Global shortcut",
    shortcut_unset: "Not set",
    shortcut_recording: "Press shortcut…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Add Command, Option, Ctrl, or Shift"
    } else {
        "Add Ctrl, Alt, or Shift"
    },
    shortcut_taken: "Shortcut already in use",
    shortcut_unsupported: "Unsupported key",
    clear: "Clear",
    autostart: "Launch at login",
    language: "Language",
    target_url: "Target URL",
    url_reset: "Reset URL",
    url_invalid: "Enter a valid URL",
    download_dir: "Download location",
    download_dir_reset: "Use default download location",
    download_dir_choose: "Choose folder",
    download_dir_invalid: "Path is invalid or not writable",
    restore: "Restore defaults",
    restored: "Defaults restored",
    save_failed: "Couldn't save",
    close: "Close",
    hide_window: "Hide window",
    open_window: "Open window",
    settings: "Settings",
    settings_menu: "Settings…",
    quit: "Quit",
    pin_on: "Unpin",
    pin_off: "Always on top",
    always_on_top: "Always on top",
    minimize: "Minimize",
    maximize: "Maximize",
    restore_down: "Restore down",
};

const JA: Labels = Labels {
    app_title: "設定",
    group_general: "一般",
    group_advanced: "詳細設定",
    shortcut: "グローバルショートカット",
    shortcut_unset: "未設定",
    shortcut_recording: "キーを押してください…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Command、Option、Ctrl、Shift のいずれかと組み合わせてください"
    } else {
        "Ctrl、Alt、Shift のいずれかと組み合わせてください"
    },
    shortcut_taken: "このショートカットは既に使用されています",
    shortcut_unsupported: "このキーには対応していません",
    clear: "クリア",
    autostart: "ログイン時に自動起動",
    language: "表示言語",
    target_url: "対象 URL",
    url_reset: "URL をデフォルトに戻す",
    url_invalid: "有効な URL を入力してください",
    download_dir: "ダウンロード先",
    download_dir_reset: "デフォルトのダウンロード先に戻す",
    download_dir_choose: "フォルダーを選択",
    download_dir_invalid: "パスが無効か、書き込みできません",
    restore: "デフォルトに戻す",
    restored: "デフォルト設定に戻しました",
    save_failed: "保存できませんでした",
    close: "閉じる",
    hide_window: "ウィンドウを非表示",
    open_window: "ウィンドウを開く",
    settings: "設定",
    settings_menu: "設定…",
    quit: "終了",
    pin_on: "最前面固定を解除",
    pin_off: "最前面に固定",
    always_on_top: "常に最前面に表示",
    minimize: "最小化",
    maximize: "最大化",
    restore_down: "元のサイズに戻す",
};
const KO: Labels = Labels {
    app_title: "설정",
    group_general: "일반",
    group_advanced: "고급",
    shortcut: "전역 단축키",
    shortcut_unset: "설정 안 됨",
    shortcut_recording: "단축키를 누르세요…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Command, Option, Ctrl 또는 Shift 키를 함께 눌러야 합니다"
    } else {
        "Ctrl, Alt 또는 Shift 키를 함께 눌러야 합니다"
    },
    shortcut_taken: "이미 사용 중인 단축키입니다",
    shortcut_unsupported: "지원하지 않는 키입니다",
    clear: "지우기",
    autostart: "로그인 시 자동 실행",
    language: "언어",
    target_url: "대상 URL",
    url_reset: "기본 URL로 복원",
    url_invalid: "올바른 URL을 입력하세요",
    download_dir: "다운로드 위치",
    download_dir_reset: "기본 다운로드 위치 사용",
    download_dir_choose: "폴더 선택",
    download_dir_invalid: "경로가 유효하지 않거나 쓸 수 없습니다",
    restore: "기본값 복원",
    restored: "기본값으로 복원됨",
    save_failed: "저장하지 못했습니다",
    close: "닫기",
    hide_window: "창 숨기기",
    open_window: "창 열기",
    settings: "설정",
    settings_menu: "설정…",
    quit: "종료",
    pin_on: "항상 위에 표시 해제",
    pin_off: "항상 위에 표시",
    always_on_top: "항상 위에 표시",
    minimize: "최소화",
    maximize: "최대화",
    restore_down: "이전 크기로 복원",
};
const ES: Labels = Labels {
    app_title: "Configuración",
    group_general: "General",
    group_advanced: "Avanzado",
    shortcut: "Atajo de teclado global",
    shortcut_unset: "Sin asignar",
    shortcut_recording: "Presiona el atajo…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Añade Command, Option, Ctrl o Mayús"
    } else {
        "Añade Ctrl, Alt o Mayús"
    },
    shortcut_taken: "El atajo ya está en uso",
    shortcut_unsupported: "Tecla no compatible",
    clear: "Borrar",
    autostart: "Ejecutar al iniciar sesión",
    language: "Idioma",
    target_url: "URL de destino",
    url_reset: "Restablecer URL",
    url_invalid: "Introduce una URL válida",
    download_dir: "Ubicación de descargas",
    download_dir_reset: "Usar ubicación de descargas predeterminada",
    download_dir_choose: "Elegir carpeta",
    download_dir_invalid: "La ruta no es válida o no se puede escribir",
    restore: "Restaurar valores predeterminados",
    restored: "Valores predeterminados restaurados",
    save_failed: "No se pudo guardar",
    close: "Cerrar",
    hide_window: "Ocultar ventana",
    open_window: "Abrir ventana",
    settings: "Configuración",
    settings_menu: "Configuración…",
    quit: "Salir",
    pin_on: "Desanclar",
    pin_off: "Siempre visible",
    always_on_top: "Siempre visible",
    minimize: "Minimizar",
    maximize: "Maximizar",
    restore_down: "Restaurar tamaño",
};
const FR: Labels = Labels {
    app_title: "Paramètres",
    group_general: "Général",
    group_advanced: "Avancé",
    shortcut: "Raccourci global",
    shortcut_unset: "Non défini",
    shortcut_recording: "Appuyez sur le raccourci…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Ajoutez Command, Option, Ctrl ou Maj"
    } else {
        "Ajoutez Ctrl, Alt ou Maj"
    },
    shortcut_taken: "Raccourci déjà utilisé",
    shortcut_unsupported: "Touche non prise en charge",
    clear: "Effacer",
    autostart: "Lancer au démarrage",
    language: "Langue de l’interface",
    target_url: "URL cible",
    url_reset: "Réinitialiser l’URL",
    url_invalid: "Saisissez une URL valide",
    download_dir: "Dossier de téléchargement",
    download_dir_reset: "Utiliser le dossier de téléchargement par défaut",
    download_dir_choose: "Choisir un dossier",
    download_dir_invalid: "Chemin non valide ou inaccessible en écriture",
    restore: "Rétablir les paramètres par défaut",
    restored: "Paramètres par défaut rétablis",
    save_failed: "Échec de l’enregistrement",
    close: "Fermer",
    hide_window: "Masquer la fenêtre",
    open_window: "Ouvrir la fenêtre",
    settings: "Paramètres",
    settings_menu: "Paramètres…",
    quit: "Quitter",
    pin_on: "Désépingler",
    pin_off: "Toujours au premier plan",
    always_on_top: "Toujours au premier plan",
    minimize: "Réduire",
    maximize: "Agrandir",
    restore_down: "Restaurer",
};
const DE: Labels = Labels {
    app_title: "Einstellungen",
    group_general: "Allgemein",
    group_advanced: "Erweitert",
    shortcut: "Globales Tastenkürzel",
    shortcut_unset: "Nicht festgelegt",
    shortcut_recording: "Tastenkürzel drücken…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Mit Command, Option, Strg oder Umschalt kombinieren"
    } else {
        "Mit Strg, Alt oder Umschalt kombinieren"
    },
    shortcut_taken: "Tastenkürzel ist bereits belegt",
    shortcut_unsupported: "Diese Taste wird nicht unterstützt",
    clear: "Löschen",
    autostart: "Bei Anmeldung starten",
    language: "Sprache",
    target_url: "Ziel-URL",
    url_reset: "URL zurücksetzen",
    url_invalid: "Bitte eine gültige URL eingeben",
    download_dir: "Downloadordner",
    download_dir_reset: "Standard-Downloadordner verwenden",
    download_dir_choose: "Ordner auswählen",
    download_dir_invalid: "Pfad ist ungültig oder nicht beschreibbar",
    restore: "Standard wiederherstellen",
    restored: "Standardeinstellungen wiederhergestellt",
    save_failed: "Speichern fehlgeschlagen",
    close: "Schließen",
    hide_window: "Fenster ausblenden",
    open_window: "Fenster öffnen",
    settings: "Einstellungen",
    settings_menu: "Einstellungen…",
    quit: "Beenden",
    pin_on: "Anheften aufheben",
    pin_off: "Immer im Vordergrund",
    always_on_top: "Immer im Vordergrund",
    minimize: "Minimieren",
    maximize: "Maximieren",
    restore_down: "Verkleinern",
};
const RU: Labels = Labels {
    app_title: "Настройки",
    group_general: "Общие",
    group_advanced: "Дополнительно",
    shortcut: "Глобальное сочетание клавиш",
    shortcut_unset: "Не задано",
    shortcut_recording: "Нажмите сочетание…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Добавьте Command, Option, Ctrl или Shift"
    } else {
        "Добавьте Ctrl, Alt или Shift"
    },
    shortcut_taken: "Сочетание уже используется",
    shortcut_unsupported: "Клавиша не поддерживается",
    clear: "Очистить",
    autostart: "Запускать при входе в систему",
    language: "Язык интерфейса",
    target_url: "Целевой URL",
    url_reset: "Сбросить URL",
    url_invalid: "Введите корректный URL",
    download_dir: "Папка загрузок",
    download_dir_reset: "Использовать папку загрузок по умолчанию",
    download_dir_choose: "Выбрать папку",
    download_dir_invalid: "Путь недопустим или недоступен для записи",
    restore: "Восстановить по умолчанию",
    restored: "Настройки по умолчанию восстановлены",
    save_failed: "Не удалось сохранить",
    close: "Закрыть",
    hide_window: "Скрыть окно",
    open_window: "Открыть окно",
    settings: "Настройки",
    settings_menu: "Настройки…",
    quit: "Выход",
    pin_on: "Открепить",
    pin_off: "Поверх всех окон",
    always_on_top: "Поверх всех окон",
    minimize: "Свернуть",
    maximize: "Развернуть",
    restore_down: "Восстановить размер",
};
const PT: Labels = Labels {
    app_title: "Configurações",
    group_general: "Geral",
    group_advanced: "Avançado",
    shortcut: "Atalho global",
    shortcut_unset: "Não definido",
    shortcut_recording: "Pressione o atalho…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Inclua Command, Option, Ctrl ou Shift"
    } else {
        "Inclua Ctrl, Alt ou Shift"
    },
    shortcut_taken: "Atalho já está em uso",
    shortcut_unsupported: "Tecla não suportada",
    clear: "Limpar",
    autostart: "Iniciar com o sistema",
    language: "Idioma",
    target_url: "URL de destino",
    url_reset: "Redefinir URL",
    url_invalid: "Digite uma URL válida",
    download_dir: "Local de download",
    download_dir_reset: "Usar local de download padrão",
    download_dir_choose: "Escolher pasta",
    download_dir_invalid: "Caminho inválido ou sem permissão de gravação",
    restore: "Restaurar padrões",
    restored: "Padrões restaurados",
    save_failed: "Não foi possível salvar",
    close: "Fechar",
    hide_window: "Ocultar janela",
    open_window: "Abrir janela",
    settings: "Configurações",
    settings_menu: "Configurações…",
    quit: "Sair",
    pin_on: "Desafixar",
    pin_off: "Sempre no topo",
    always_on_top: "Sempre no topo",
    minimize: "Minimizar",
    maximize: "Maximizar",
    restore_down: "Restaurar",
};
const IT: Labels = Labels {
    app_title: "Impostazioni",
    group_general: "Generali",
    group_advanced: "Avanzate",
    shortcut: "Scorciatoia globale",
    shortcut_unset: "Non impostata",
    shortcut_recording: "Premi la scorciatoia…",
    shortcut_invalid: if cfg!(target_os = "macos") {
        "Aggiungi Command, Option, Ctrl o Maiusc"
    } else {
        "Aggiungi Ctrl, Alt o Maiusc"
    },
    shortcut_taken: "Scorciatoia già in uso",
    shortcut_unsupported: "Tasto non supportato",
    clear: "Rimuovi",
    autostart: "Avvia all'accesso",
    language: "Lingua",
    target_url: "URL di destinazione",
    url_reset: "Ripristina URL",
    url_invalid: "Inserisci un URL valido",
    download_dir: "Cartella di download",
    download_dir_reset: "Usa la cartella di download predefinita",
    download_dir_choose: "Scegli cartella",
    download_dir_invalid: "Percorso non valido o non scrivibile",
    restore: "Ripristina predefiniti",
    restored: "Impostazioni predefinite ripristinate",
    save_failed: "Salvataggio non riuscito",
    close: "Chiudi",
    hide_window: "Nascondi finestra",
    open_window: "Apri finestra",
    settings: "Impostazioni",
    settings_menu: "Impostazioni…",
    quit: "Esci",
    pin_on: "Disattiva sempre in primo piano",
    pin_off: "Sempre in primo piano",
    always_on_top: "Sempre in primo piano",
    minimize: "Riduci a icona",
    maximize: "Ingrandisci",
    restore_down: "Ripristina",
};

#[derive(Clone, Copy)]
struct LanguagePack {
    native_name: &'static str,
    labels: &'static Labels,
    file_fallback: &'static str,
    download_started_with_folder: &'static str,
    download_started_without_folder: &'static str,
    download_done_with_folder: &'static str,
    download_done_without_folder: &'static str,
    download_failed: &'static str,
    download_status_downloading: &'static str,
    download_status_done: &'static str,
    download_status_failed: &'static str,
    downloads_region: &'static str,
    download_open_title: &'static str,
    download_dir_with_path: &'static str,
}

fn pack(language: Language) -> LanguagePack {
    match language {
        Language::Zh => LanguagePack {
            native_name: "简体中文",
            labels: &ZH,
            file_fallback: "文件",
            download_started_with_folder: "正在下载 {name} 到 {folder}",
            download_started_without_folder: "正在下载 {name}",
            download_done_with_folder: "已下载 {name} 到 {folder}",
            download_done_without_folder: "已下载 {name}",
            download_failed: "下载失败：{name}",
            download_status_downloading: "下载中",
            download_status_done: "已下载",
            download_status_failed: "下载失败",
            downloads_region: "下载",
            download_open_title: "已下载：打开文件：{name}",
            download_dir_with_path: "下载位置：{path}",
        },
        Language::ZhTw => LanguagePack {
            native_name: "繁體中文（中國台灣）",
            labels: &ZH_TW,
            file_fallback: "檔案",
            download_started_with_folder: "正在下載 {name} 至 {folder}",
            download_started_without_folder: "正在下載 {name}",
            download_done_with_folder: "已下載 {name} 至 {folder}",
            download_done_without_folder: "已下載 {name}",
            download_failed: "下載失敗：{name}",
            download_status_downloading: "下載中",
            download_status_done: "已下載",
            download_status_failed: "下載失敗",
            downloads_region: "下載",
            download_open_title: "已下載：開啟檔案：{name}",
            download_dir_with_path: "下載位置：{path}",
        },
        Language::ZhHk => LanguagePack {
            native_name: "繁體中文（中國香港）",
            labels: &ZH_HK,
            file_fallback: "檔案",
            download_started_with_folder: "正在下載 {name} 至 {folder}",
            download_started_without_folder: "正在下載 {name}",
            download_done_with_folder: "已下載 {name} 至 {folder}",
            download_done_without_folder: "已下載 {name}",
            download_failed: "下載失敗：{name}",
            download_status_downloading: "下載中",
            download_status_done: "已下載",
            download_status_failed: "下載失敗",
            downloads_region: "下載",
            download_open_title: "已下載：開啟檔案：{name}",
            download_dir_with_path: "下載位置：{path}",
        },
        Language::En => LanguagePack {
            native_name: "English",
            labels: &EN,
            file_fallback: "file",
            download_started_with_folder: "Downloading {name} to {folder}",
            download_started_without_folder: "Downloading {name}",
            download_done_with_folder: "Downloaded {name} to {folder}",
            download_done_without_folder: "Downloaded {name}",
            download_failed: "Download failed: {name}",
            download_status_downloading: "Downloading",
            download_status_done: "Downloaded",
            download_status_failed: "Download failed",
            downloads_region: "Downloads",
            download_open_title: "Downloaded: Open file: {name}",
            download_dir_with_path: "Download location: {path}",
        },
        Language::Es => LanguagePack {
            native_name: "Español",
            labels: &ES,
            file_fallback: "archivo",
            download_started_with_folder: "Descargando {name} en {folder}",
            download_started_without_folder: "Descargando {name}",
            download_done_with_folder: "Descarga completada: {name} en {folder}",
            download_done_without_folder: "Descarga completada: {name}",
            download_failed: "Error al descargar: {name}",
            download_status_downloading: "Descargando",
            download_status_done: "Descargado",
            download_status_failed: "Error de descarga",
            downloads_region: "Descargas",
            download_open_title: "Descargado: Abrir archivo: {name}",
            download_dir_with_path: "Ubicación de descargas: {path}",
        },
        Language::Ja => LanguagePack {
            native_name: "日本語",
            labels: &JA,
            file_fallback: "ファイル",
            download_started_with_folder: "{name}を{folder}にダウンロード中",
            download_started_without_folder: "{name}をダウンロード中",
            download_done_with_folder: "{name}を{folder}にダウンロードしました",
            download_done_without_folder: "{name}をダウンロードしました",
            download_failed: "{name}のダウンロードに失敗しました",
            download_status_downloading: "ダウンロード中",
            download_status_done: "ダウンロード済み",
            download_status_failed: "ダウンロード失敗",
            downloads_region: "ダウンロード",
            download_open_title: "ダウンロード済み：ファイルを開く：{name}",
            download_dir_with_path: "ダウンロード先：{path}",
        },
        Language::Ko => LanguagePack {
            native_name: "한국어",
            labels: &KO,
            file_fallback: "파일",
            download_started_with_folder: "{folder}에 {name} 다운로드 중",
            download_started_without_folder: "{name} 다운로드 중",
            download_done_with_folder: "{folder}에 {name} 다운로드 완료",
            download_done_without_folder: "{name} 다운로드 완료",
            download_failed: "다운로드 실패: {name}",
            download_status_downloading: "다운로드 중",
            download_status_done: "다운로드 완료",
            download_status_failed: "다운로드 실패",
            downloads_region: "다운로드",
            download_open_title: "다운로드 완료: 파일 열기: {name}",
            download_dir_with_path: "다운로드 위치: {path}",
        },
        Language::Fr => LanguagePack {
            native_name: "Français",
            labels: &FR,
            file_fallback: "fichier",
            download_started_with_folder: "Téléchargement en cours\u{a0}: {name} dans {folder}",
            download_started_without_folder: "Téléchargement en cours\u{a0}: {name}",
            download_done_with_folder: "Téléchargement terminé\u{a0}: {name} dans {folder}",
            download_done_without_folder: "Téléchargement terminé\u{a0}: {name}",
            download_failed: "Échec du téléchargement\u{a0}: {name}",
            download_status_downloading: "Téléchargement",
            download_status_done: "Téléchargé",
            download_status_failed: "Échec du téléchargement",
            downloads_region: "Téléchargements",
            download_open_title: "Téléchargé\u{a0}: Ouvrir le fichier\u{a0}: {name}",
            download_dir_with_path: "Dossier de téléchargement\u{a0}: {path}",
        },
        Language::De => LanguagePack {
            native_name: "Deutsch",
            labels: &DE,
            file_fallback: "Datei",
            download_started_with_folder: "„{name}“ wird nach {folder} heruntergeladen",
            download_started_without_folder: "„{name}“ wird heruntergeladen",
            download_done_with_folder: "„{name}“ wurde nach {folder} heruntergeladen",
            download_done_without_folder: "„{name}“ wurde heruntergeladen",
            download_failed: "Download von „{name}“ fehlgeschlagen",
            download_status_downloading: "Wird geladen",
            download_status_done: "Heruntergeladen",
            download_status_failed: "Fehlgeschlagen",
            downloads_region: "Downloads",
            download_open_title: "Heruntergeladen: Datei öffnen: {name}",
            download_dir_with_path: "Downloadordner: {path}",
        },
        Language::Ru => LanguagePack {
            native_name: "Русский",
            labels: &RU,
            file_fallback: "файл",
            download_started_with_folder: "Загрузка: {name} в {folder}",
            download_started_without_folder: "Загрузка: {name}",
            download_done_with_folder: "Загружено: {name} в {folder}",
            download_done_without_folder: "Загружено: {name}",
            download_failed: "Не удалось загрузить: {name}",
            download_status_downloading: "Загрузка",
            download_status_done: "Загружено",
            download_status_failed: "Ошибка загрузки",
            downloads_region: "Загрузки",
            download_open_title: "Загружено: Открыть файл: {name}",
            download_dir_with_path: "Папка загрузок: {path}",
        },
        Language::Pt => LanguagePack {
            native_name: "Português",
            labels: &PT,
            file_fallback: "arquivo",
            download_started_with_folder: "Baixando {name} em {folder}",
            download_started_without_folder: "Baixando {name}",
            download_done_with_folder: "Download concluído: {name} em {folder}",
            download_done_without_folder: "Download concluído: {name}",
            download_failed: "Falha no download: {name}",
            download_status_downloading: "Baixando",
            download_status_done: "Concluído",
            download_status_failed: "Falha no download",
            downloads_region: "Downloads",
            download_open_title: "Concluído: Abrir arquivo: {name}",
            download_dir_with_path: "Local de download: {path}",
        },
        Language::It => LanguagePack {
            native_name: "Italiano",
            labels: &IT,
            file_fallback: "file",
            download_started_with_folder: "Download di {name} in {folder}",
            download_started_without_folder: "Download di {name}",
            download_done_with_folder: "Download completato: {name} in {folder}",
            download_done_without_folder: "Download completato: {name}",
            download_failed: "Download non riuscito: {name}",
            download_status_downloading: "Download in corso",
            download_status_done: "Completato",
            download_status_failed: "Download non riuscito",
            downloads_region: "Download",
            download_open_title: "Completato: Apri file: {name}",
            download_dir_with_path: "Cartella di download: {path}",
        },
    }
}

pub fn labels(language: Language) -> &'static Labels {
    pack(language).labels
}

pub fn native_name(language: Language) -> &'static str {
    pack(language).native_name
}

pub fn download_started(language: Language, name: &str, folder: &str) -> String {
    let pack = pack(language);
    let name = if name.is_empty() {
        pack.file_fallback
    } else {
        name
    };
    let template = if folder.is_empty() {
        pack.download_started_without_folder
    } else {
        pack.download_started_with_folder
    };
    fill_template(template, name, folder)
}

pub fn download_done(language: Language, name: &str, folder: &str) -> String {
    let pack = pack(language);
    let name = if name.is_empty() {
        pack.file_fallback
    } else {
        name
    };
    let template = if folder.is_empty() {
        pack.download_done_without_folder
    } else {
        pack.download_done_with_folder
    };
    fill_template(template, name, folder)
}

pub fn download_failed(language: Language, name: &str) -> String {
    let pack = pack(language);
    let name = if name.is_empty() {
        pack.file_fallback
    } else {
        name
    };
    fill_template(pack.download_failed, name, "")
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadCopy {
    pub lang: &'static str,
    pub downloading: &'static str,
    pub done: &'static str,
    pub failed: &'static str,
    pub region: &'static str,
    pub open_title: &'static str,
    pub file_fallback: &'static str,
}

pub fn download_copy(language: Language) -> DownloadCopy {
    let pack = pack(language);
    DownloadCopy {
        lang: language.html_lang(),
        downloading: pack.download_status_downloading,
        done: pack.download_status_done,
        failed: pack.download_status_failed,
        region: pack.downloads_region,
        open_title: pack.download_open_title,
        file_fallback: pack.file_fallback,
    }
}

pub fn download_folder_aria(language: Language, path: &str) -> String {
    if path.is_empty() {
        return labels(language).download_dir.to_string();
    }
    pack(language)
        .download_dir_with_path
        .replace("{path}", path)
}

fn fill_template(template: &str, name: &str, folder: &str) -> String {
    let mut result = String::with_capacity(template.len() + name.len() + folder.len());
    let mut rest = template;
    loop {
        let Some(open) = rest.find('{') else {
            result.push_str(rest);
            break;
        };
        result.push_str(&rest[..open]);
        let tail = &rest[open..];
        if let Some(next) = tail.strip_prefix("{name}") {
            result.push_str(name);
            rest = next;
        } else if let Some(next) = tail.strip_prefix("{folder}") {
            result.push_str(folder);
            rest = next;
        } else {
            result.push('{');
            rest = &tail[1..];
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_notices_cover_edges() {
        assert_eq!(
            download_started(Language::Zh, "a.pdf", "C:\\dir"),
            "正在下载 a.pdf 到 C:\\dir"
        );
        assert_eq!(
            download_started(Language::En, "a.pdf", ""),
            "Downloading a.pdf"
        );
        assert_eq!(download_started(Language::En, "", ""), "Downloading file");
        assert_eq!(
            download_done(Language::Zh, "a.pdf", "C:\\dir"),
            "已下载 a.pdf 到 C:\\dir"
        );
        assert_eq!(download_done(Language::En, "a.pdf", ""), "Downloaded a.pdf");
        assert_eq!(download_done(Language::En, "", ""), "Downloaded file");
        assert_eq!(download_failed(Language::Zh, ""), "下载失败：文件");
        assert_eq!(
            download_failed(Language::En, "a.pdf"),
            "Download failed: a.pdf"
        );
        assert_eq!(
            download_done(Language::En, "{folder}.pdf", "C:\\\\dir"),
            "Downloaded {folder}.pdf to C:\\\\dir"
        );
        assert_eq!(
            download_done(Language::En, "a.pdf", "C:\\\\{name}"),
            "Downloaded a.pdf to C:\\\\{name}"
        );
    }

    #[test]
    fn all_languages_have_complete_labels() {
        for language in Language::ALL {
            let value = serde_json::to_value(labels(language)).unwrap();
            let object = value.as_object().unwrap();
            assert_eq!(object.len(), 34, "{language:?}");
            for (key, value) in object {
                let text = value.as_str().unwrap_or_default();
                assert!(!text.trim().is_empty(), "{language:?} {key}");
            }
            let done = download_done(language, "a.pdf", "C:\\dir");
            assert!(
                done.contains("a.pdf") && done.contains("C:\\dir"),
                "{language:?}"
            );
            let done = download_done(language, "", "");
            assert!(!done.is_empty(), "{language:?}");
            assert!(
                !done.contains("{name}") && !done.contains("{folder}"),
                "{language:?}"
            );
            let started = download_started(language, "a.pdf", "C:\\dir");
            assert!(
                started.contains("a.pdf") && started.contains("C:\\dir"),
                "{language:?}"
            );
            let started = download_started(language, "", "");
            assert!(!started.is_empty(), "{language:?}");
            assert!(
                !started.contains("{name}") && !started.contains("{folder}"),
                "{language:?}"
            );
            let copy = download_copy(language);
            for text in [
                copy.downloading,
                copy.done,
                copy.failed,
                copy.region,
                copy.open_title,
                copy.file_fallback,
            ] {
                assert!(!text.trim().is_empty(), "{language:?}");
            }
            assert!(copy.open_title.contains("{name}"), "{language:?}");
            let title = copy.open_title.replace("{name}", "a.pdf");
            assert!(title.contains("a.pdf"), "{language:?}");
            assert!(!title.contains("{name}"), "{language:?}");
            assert!(!copy.lang.trim().is_empty(), "{language:?}");
            let folder = download_folder_aria(language, "C:\\dir");
            assert!(folder.contains("C:\\dir"), "{language:?}");
            assert!(!folder.contains("{path}"), "{language:?}");
            assert!(!download_folder_aria(language, "").trim().is_empty());
            let failed = download_failed(language, "a.pdf");
            assert!(failed.contains("a.pdf"), "{language:?}");
            let failed = download_failed(language, "");
            assert!(!failed.is_empty(), "{language:?}");
            assert!(
                !failed.contains("{name}") && !failed.contains("{folder}"),
                "{language:?}"
            );
        }
    }

    #[test]
    fn native_names_and_regional_copy_are_distinct() {
        let mut names = std::collections::HashSet::new();
        for language in Language::ALL {
            let name = native_name(language);
            assert!(!name.trim().is_empty(), "{language:?}");
            assert!(names.insert(name), "duplicate native name {name}");
        }
        assert_eq!(native_name(Language::Zh), "简体中文");
        assert_eq!(native_name(Language::ZhTw), "繁體中文（中國台灣）");
        assert_eq!(native_name(Language::ZhHk), "繁體中文（中國香港）");
        assert_eq!(labels(Language::ZhTw).shortcut, "全域快速鍵");
        assert_eq!(labels(Language::ZhHk).shortcut, "全域快捷鍵");
        assert_eq!(
            download_done(Language::ZhTw, "a.pdf", "C:\\dir"),
            "已下載 a.pdf 至 C:\\dir"
        );
        assert_eq!(download_failed(Language::ZhHk, ""), "下載失敗：檔案");
        assert_eq!(
            download_copy(Language::En).open_title,
            "Downloaded: Open file: {name}"
        );
        assert_eq!(
            download_folder_aria(Language::Zh, "C:\\dir"),
            "下载位置：C:\\dir"
        );
        assert_eq!(download_folder_aria(Language::En, ""), "Download location");
    }
}
