use serde::Serialize;

use crate::settings::Language;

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
    shortcut_invalid: "需搭配 Ctrl、Alt 或 Shift",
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

const EN: Labels = Labels {
    app_title: "Settings",
    group_general: "General",
    group_advanced: "Advanced",
    shortcut: "Global shortcut",
    shortcut_unset: "Not set",
    shortcut_recording: "Press shortcut…",
    shortcut_invalid: "Add Ctrl, Alt, or Shift",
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

pub fn labels(language: Language) -> &'static Labels {
    match language {
        Language::Zh => &ZH,
        Language::En => &EN,
    }
}

pub fn download_done(language: Language, name: &str, folder: &str) -> String {
    let name = if name.is_empty() {
        match language {
            Language::Zh => "文件",
            Language::En => "file",
        }
    } else {
        name
    };
    match (language, folder.is_empty()) {
        (Language::Zh, true) => format!("已下载 {name}"),
        (Language::En, true) => format!("Downloaded {name}"),
        (Language::Zh, false) => format!("已下载 {name} 到 {folder}"),
        (Language::En, false) => format!("Downloaded {name} to {folder}"),
    }
}

pub fn download_failed(language: Language, name: &str) -> String {
    let name = if name.is_empty() {
        match language {
            Language::Zh => "文件",
            Language::En => "file",
        }
    } else {
        name
    };
    match language {
        Language::Zh => format!("下载失败：{name}"),
        Language::En => format!("Download failed: {name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_notices_cover_edges() {
        assert_eq!(
            download_done(Language::Zh, "a.pdf", "C:\\dir"),
            "已下载 a.pdf 到 C:\\dir"
        );
        assert_eq!(download_done(Language::En, "a.pdf", ""), "Downloaded a.pdf");
        assert_eq!(download_done(Language::En, "", ""), "Downloaded file");
        assert_eq!(download_failed(Language::Zh, ""), "下载失败：文件");
        assert_eq!(download_failed(Language::En, "a.pdf"), "Download failed: a.pdf");
    }
}
