//! User configuration stored in `~/.config/menew/config.json`.
//!
//! Reading never fails: a missing, unreadable or malformed file yields the defaults.

use crate::quick_links::QuickLink;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Feature modules enabled at startup. Missing keys preserve the historical defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Modules {
    pub clipboard: bool,
    pub actions: bool,
    pub notes: bool,
}

impl Default for Modules {
    fn default() -> Self {
        Self { clipboard: true, actions: true, notes: true }
    }
}

/// How a clipboard entry is delivered to the previously focused application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PasteMode {
    /// Inject Ctrl+V through uinput when `/dev/uinput` is writable, otherwise copy only.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// Only copy to the clipboard and show a notification.
    #[serde(rename = "copy-only")]
    CopyOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub modules: Modules,
    /// Shortcut IDs explicitly disabled by the user. Unknown IDs are retained.
    pub disabled_shortcuts: Vec<String>,
    pub paste_mode: PasteMode,
    /// Quick links of the palette (`{q}` is where the typed text goes). When the key is missing the
    /// default list of the Mac app is used; when present it replaces that list.
    pub quick_links: Option<Vec<QuickLink>>,
    /// World clocks: tz database names ("Europe/Lisbon"). Settings come in Phase 11.
    pub world_clocks: Vec<String>,
    /// A 5 minute break after a focus session (on by default, like the Mac).
    pub focus_breaks: bool,
    /// Apps whose copies are not kept (`ignoredApps` on the Mac): the application id or window class,
    /// e.g. "org.keepassxc.KeePassXC". Only applied where the desktop tells which app copied (GNOME).
    pub clipboard_ignored_apps: Vec<String>,
    /// How many unpinned entries the history keeps (`maxItems`: 300, never below 20).
    pub clipboard_max_items: usize,
    /// Entries older than this many days are removed; 0 keeps them (`autoDeleteDays`).
    pub clipboard_auto_delete_days: u32,
    /// Read the text of copied images with tesseract (`clipboardOCR`, on by default).
    pub clipboard_ocr: bool,
    /// Check for updates by itself, every 24 hours (`SUEnableAutomaticChecks`, on by default like the Mac).
    pub auto_update_check: bool,
    /// Metrics shown in the tray Title and ToolTip, from `cpu cpuGraph ram net disk battery` (the Mac's `menuBarItems`). Empty (the default) samples nothing until the user turns the metrics on in `menew settings`.
    pub monitor_tray_items: Vec<String>,
    /// Apps "Quit all apps" never closes (`neverQuit` on the Mac): desktop ids or program names.
    pub never_quit: Vec<String>,
    /// The interface language: `en`, `pt`, `de`, `es` or `zh`. `None` follows the desktop (the Mac's
    /// "System" choice), which is also what an unknown value means.
    pub language: Option<String>,
    /// The notification on how to turn on the GNOME extension was shown (it is shown only once).
    pub gnome_extension_hint_shown: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modules: Modules::default(),
            disabled_shortcuts: Vec::new(),
            paste_mode: PasteMode::Auto,
            quick_links: None,
            world_clocks: vec![],
            focus_breaks: true,
            clipboard_ignored_apps: vec![],
            clipboard_max_items: crate::clip_item::DEFAULT_MAX_ITEMS,
            clipboard_auto_delete_days: 0,
            clipboard_ocr: true,
            auto_update_check: true,
            monitor_tray_items: Vec::new(),
            never_quit: vec![],
            language: None,
            gnome_extension_hint_shown: false,
        }
    }
}

/// Resolve the user config directory from the environment values (pure, testable).
/// `xdg_config_home` is only honoured when it is an absolute path, per the XDG spec.
pub fn config_dir_from(xdg_config_home: Option<&str>, home: Option<&Path>) -> PathBuf {
    if let Some(x) = xdg_config_home {
        let p = Path::new(x);
        if p.is_absolute() {
            return p.to_path_buf();
        }
    }
    match home {
        Some(h) => h.join(".config"),
        None => PathBuf::from(".config"),
    }
}

/// The real user config directory (`$XDG_CONFIG_HOME` or `$HOME/.config`; `%APPDATA%` on Windows,
/// which has no `HOME`).
pub fn config_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(dir) = dirs::config_dir() {
        return dir;
    }
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    config_dir_from(xdg.as_deref().filter(|s| !s.is_empty()), home.as_deref())
}

impl Config {
    pub fn path_in(config_dir: &Path) -> PathBuf {
        config_dir.join("menew").join("config.json")
    }

    pub fn default_path() -> PathBuf {
        Self::path_in(&config_dir())
    }

    /// Load from `path`; any problem yields the defaults.
    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn load() -> Self {
        Self::load_from(&Self::default_path())
    }

    /// Like [`load_from`](Self::load_from), but `None` when the file exists and cannot be read or parsed,
    /// so a caller that saves never replaces a file with a typo by the defaults. A missing file is the defaults.
    pub fn load_existing_from(path: &Path) -> Option<Self> {
        match std::fs::read_to_string(path) {
            Ok(s) => serde_json::from_str(&s).ok(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Self::default()),
            Err(_) => None,
        }
    }

    /// Write the file the daemon reads at startup (`~/.config/menew/config.json`).
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&Self::default_path())
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            crate::private_fs::create_private_dir(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(std::io::Error::other)?;
        // atomic: a crash while writing never leaves a half-written config.json
        crate::private_fs::write_private(path, (json + "\n").as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_and_shortcuts_default_and_round_trip() {
        let old: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(old.modules, Modules::default());
        assert!(old.disabled_shortcuts.is_empty());
        let partial: Config = serde_json::from_str(r#"{"modules":{"clipboard":false}}"#).unwrap();
        assert!(!partial.modules.clipboard);
        assert!(partial.modules.actions && partial.modules.notes);
        let cfg = Config { modules: partial.modules, disabled_shortcuts: vec!["capture".into()], ..old };
        assert_eq!(serde_json::from_str::<Config>(&serde_json::to_string(&cfg).unwrap()).unwrap(), cfg);
    }

    #[test]
    fn load_existing_refuses_a_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = Config::path_in(dir.path());
        assert_eq!(Config::load_existing_from(&path), Some(Config::default()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Config::load_existing_from(&path), None);
        std::fs::write(&path, r#"{"gnome_extension_hint_shown": true}"#).unwrap();
        assert!(Config::load_existing_from(&path).unwrap().gnome_extension_hint_shown);
    }

    #[test]
    fn missing_file_yields_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = Config::load_from(&Config::path_in(dir.path()));
        assert_eq!(cfg, Config::default());
        assert_eq!(cfg.paste_mode, PasteMode::Auto);
    }

    #[test]
    fn save_then_load_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = Config::path_in(dir.path());
        let cfg = Config { paste_mode: PasteMode::CopyOnly, ..Config::default() };
        cfg.save_to(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"copy-only\""), "{text}");
        assert_eq!(Config::load_from(&path), cfg);
    }

    #[test]
    fn parses_documented_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("c.json");
        std::fs::write(&path, r#"{"paste_mode": "auto"}"#).unwrap();
        assert_eq!(Config::load_from(&path).paste_mode, PasteMode::Auto);
        std::fs::write(&path, r#"{"paste_mode": "copy-only"}"#).unwrap();
        assert_eq!(Config::load_from(&path).paste_mode, PasteMode::CopyOnly);
    }

    #[test]
    fn auto_update_check_is_on_by_default_and_can_be_turned_off() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("c.json");
        assert!(Config::default().auto_update_check);
        std::fs::write(&path, r#"{"paste_mode": "auto"}"#).unwrap();
        assert!(Config::load_from(&path).auto_update_check);
        std::fs::write(&path, r#"{"auto_update_check": false}"#).unwrap();
        assert!(!Config::load_from(&path).auto_update_check);
    }

    #[test]
    fn language_is_saved_and_missing_means_follow_the_desktop() {
        let dir = tempfile::tempdir().unwrap();
        let path = Config::path_in(dir.path());
        assert_eq!(Config::default().language, None);
        let cfg = Config { language: Some("pt".into()), ..Config::default() };
        cfg.save_to(&path).unwrap();
        assert_eq!(Config::load_from(&path).language.as_deref(), Some("pt"));
        std::fs::write(&path, r#"{"paste_mode": "auto"}"#).unwrap();
        assert_eq!(Config::load_from(&path).language, None);
    }

    #[test]
    fn malformed_or_unknown_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("c.json");
        std::fs::write(&path, "not json {").unwrap();
        assert_eq!(Config::load_from(&path), Config::default());
        std::fs::write(&path, r#"{"paste_mode": "bogus"}"#).unwrap();
        assert_eq!(Config::load_from(&path), Config::default());
        // an object without the key keeps the default, unknown keys are ignored
        std::fs::write(&path, r#"{"other": 1}"#).unwrap();
        assert_eq!(Config::load_from(&path), Config::default());
    }

    #[test]
    fn config_dir_resolution() {
        let home = Path::new("/home/u");
        assert_eq!(config_dir_from(None, Some(home)), PathBuf::from("/home/u/.config"));
        assert_eq!(config_dir_from(Some("/x/cfg"), Some(home)), PathBuf::from("/x/cfg"));
        // relative XDG_CONFIG_HOME is ignored
        assert_eq!(config_dir_from(Some("rel"), Some(home)), PathBuf::from("/home/u/.config"));
    }
}
