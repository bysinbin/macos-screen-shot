use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub area_hotkey_modifier: String,
    pub area_hotkey_key: String,

    pub fullscreen_hotkey_modifier: String,
    pub fullscreen_hotkey_key: String,

    pub pin_hotkey_modifier: String,
    pub pin_hotkey_key: String,

    pub auto_copy_to_clipboard: bool,
    pub auto_save_to_folder: bool,
    pub save_directory: String,
    pub image_format: String,
    pub show_magnifier: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let desktop = dirs::desktop_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .to_string_lossy()
            .to_string();

        #[cfg(target_os = "macos")]
        let (area_mod, area_key, fs_mod, fs_key, pin_mod, pin_key) = (
            "ALT",  // ⌥A
            "KeyA",
            "ALT",  // ⌥S
            "KeyS",
            "ALT",  // ⌥P
            "KeyP",
        );

        // On Windows, Win+Shift+S (Snipping Tool) and Win+Shift+P are commonly reserved,
        // so default to: Win+Shift+A (Area), Win+Shift+X (Fullscreen), Alt+P (Pin).
        #[cfg(not(target_os = "macos"))]
        let (area_mod, area_key, fs_mod, fs_key, pin_mod, pin_key) = (
            "CMD_SHIFT", // Win+Shift+A
            "KeyA",
            "CMD_SHIFT", // Win+Shift+X
            "KeyX",
            "ALT",       // Alt+P
            "KeyP",
        );

        Self {
            area_hotkey_modifier: area_mod.to_string(),
            area_hotkey_key: area_key.to_string(),

            fullscreen_hotkey_modifier: fs_mod.to_string(),
            fullscreen_hotkey_key: fs_key.to_string(),

            pin_hotkey_modifier: pin_mod.to_string(),
            pin_hotkey_key: pin_key.to_string(),

            auto_copy_to_clipboard: true,
            auto_save_to_folder: false,
            save_directory: desktop,
            image_format: "PNG".to_string(),
            show_magnifier: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("macos_screenshot");
        let _ = fs::create_dir_all(&config_dir);
        config_dir.join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
        let default_cfg = Self::default();
        let _ = default_cfg.save();
        default_cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("JSON serialize error: {e}"))?;
        fs::write(&path, json).map_err(|e| format!("Save config error: {e}"))?;
        Ok(())
    }

    pub fn file_extension(&self) -> &'static str {
        if self.image_format.eq_ignore_ascii_case("JPEG")
            || self.image_format.eq_ignore_ascii_case("JPG")
        {
            "jpg"
        } else {
            "png"
        }
    }

    pub fn parse_modifier(s: &str) -> Option<Modifiers> {
        match s {
            "ALT" => Some(Modifiers::ALT),
            "CMD_SHIFT" => Some(Modifiers::META | Modifiers::SHIFT),
            "CTRL_SHIFT" => Some(Modifiers::CONTROL | Modifiers::SHIFT),
            "CTRL_ALT" => Some(Modifiers::CONTROL | Modifiers::ALT),
            "CMD_ALT" => Some(Modifiers::META | Modifiers::ALT),
            _ => Some(Modifiers::ALT),
        }
    }

    pub fn parse_code(s: &str) -> Code {
        match s {
            "KeyA" => Code::KeyA,
            "KeyB" => Code::KeyB,
            "KeyC" => Code::KeyC,
            "KeyD" => Code::KeyD,
            "KeyF" => Code::KeyF,
            "KeyP" => Code::KeyP,
            "KeyR" => Code::KeyR,
            "KeyS" => Code::KeyS,
            "KeyX" => Code::KeyX,
            "Digit1" => Code::Digit1,
            "Digit2" => Code::Digit2,
            "Digit3" => Code::Digit3,
            "Digit4" => Code::Digit4,
            _ => Code::KeyA,
        }
    }

    pub fn to_area_hotkey(&self) -> HotKey {
        HotKey::new(
            Self::parse_modifier(&self.area_hotkey_modifier),
            Self::parse_code(&self.area_hotkey_key),
        )
    }

    pub fn to_fullscreen_hotkey(&self) -> HotKey {
        HotKey::new(
            Self::parse_modifier(&self.fullscreen_hotkey_modifier),
            Self::parse_code(&self.fullscreen_hotkey_key),
        )
    }

    pub fn to_pin_hotkey(&self) -> HotKey {
        HotKey::new(
            Self::parse_modifier(&self.pin_hotkey_modifier),
            Self::parse_code(&self.pin_hotkey_key),
        )
    }

    pub fn modifier_options() -> &'static [(&'static str, &'static str)] {
        #[cfg(target_os = "macos")]
        {
            &[
                ("ALT", "⌥ (Option)"),
                ("CMD_SHIFT", "⌘ + ⇧ (Cmd + Shift)"),
                ("CTRL_SHIFT", "⌃ + ⇧ (Ctrl + Shift)"),
                ("CTRL_ALT", "⌃ + ⌥ (Ctrl + Option)"),
                ("CMD_ALT", "⌘ + ⌥ (Cmd + Option)"),
            ]
        }

        #[cfg(not(target_os = "macos"))]
        {
            &[
                ("CMD_SHIFT", "Win + Shift"),
                ("CTRL_SHIFT", "Ctrl + Shift"),
                ("ALT", "Alt"),
                ("CTRL_ALT", "Ctrl + Alt"),
                ("CMD_ALT", "Win + Alt"),
            ]
        }
    }

    pub fn modifier_display(m: &str) -> &'static str {
        #[cfg(target_os = "macos")]
        {
            match m {
                "ALT" => "⌥ (Option)",
                "CMD_SHIFT" => "⌘ + ⇧ (Cmd + Shift)",
                "CTRL_SHIFT" => "⌃ + ⇧ (Ctrl + Shift)",
                "CTRL_ALT" => "⌃ + ⌥ (Ctrl + Option)",
                "CMD_ALT" => "⌘ + ⌥ (Cmd + Option)",
                _ => "⌥ (Option)",
            }
        }

        #[cfg(not(target_os = "macos"))]
        {
            match m {
                "ALT" => "Alt",
                "CMD_SHIFT" => "Win + Shift",
                "CTRL_SHIFT" => "Ctrl + Shift",
                "CTRL_ALT" => "Ctrl + Alt",
                "CMD_ALT" => "Win + Alt",
                _ => "Win + Shift",
            }
        }
    }

    pub fn key_display(k: &str) -> &'static str {
        match k {
            "KeyA" => "A",
            "KeyB" => "B",
            "KeyC" => "C",
            "KeyD" => "D",
            "KeyF" => "F",
            "KeyP" => "P",
            "KeyR" => "R",
            "KeyS" => "S",
            "KeyX" => "X",
            "Digit1" => "1",
            "Digit2" => "2",
            "Digit3" => "3",
            "Digit4" => "4",
            _ => "A",
        }
    }

    pub fn hotkey_full_label(modifier: &str, key: &str) -> String {
        #[cfg(target_os = "macos")]
        let mod_sym = match modifier {
            "ALT" => "⌥",
            "CMD_SHIFT" => "⌘⇧",
            "CTRL_SHIFT" => "⌃⇧",
            "CTRL_ALT" => "⌃⌥",
            "CMD_ALT" => "⌘⌥",
            _ => "⌥",
        };

        #[cfg(not(target_os = "macos"))]
        let mod_sym = match modifier {
            "ALT" => "Alt+",
            "CMD_SHIFT" => "Win+Shift+",
            "CTRL_SHIFT" => "Ctrl+Shift+",
            "CTRL_ALT" => "Ctrl+Alt+",
            "CMD_ALT" => "Win+Alt+",
            _ => "Win+Shift+",
        };

        format!("{}{}", mod_sym, Self::key_display(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkeys_match_platform() {
        let cfg = AppConfig::default();
        #[cfg(target_os = "windows")]
        {
            assert_eq!(cfg.area_hotkey_modifier, "CMD_SHIFT");
            assert_eq!(cfg.area_hotkey_key, "KeyA");
            assert_eq!(
                AppConfig::hotkey_full_label(&cfg.area_hotkey_modifier, &cfg.area_hotkey_key),
                "Win+Shift+A"
            );
            assert_eq!(
                AppConfig::hotkey_full_label(
                    &cfg.fullscreen_hotkey_modifier,
                    &cfg.fullscreen_hotkey_key
                ),
                "Win+Shift+X"
            );
            assert_eq!(
                AppConfig::hotkey_full_label(&cfg.pin_hotkey_modifier, &cfg.pin_hotkey_key),
                "Alt+P"
            );
        }
        assert_eq!(cfg.file_extension(), "png");
    }

    #[test]
    fn ctrl_shift_modifier_parses() {
        let m = AppConfig::parse_modifier("CTRL_SHIFT");
        assert_eq!(m, Some(Modifiers::CONTROL | Modifiers::SHIFT));
        assert_eq!(AppConfig::parse_code("KeyF"), Code::KeyF);
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "Requires an interactive Windows desktop session without ScreenShot already running"]
    fn default_windows_hotkeys_register_cleanly() {
        use global_hotkey::GlobalHotKeyManager;

        let cfg = AppConfig::default();
        let manager = GlobalHotKeyManager::new().expect("GlobalHotKeyManager init failed");
        let area = cfg.to_area_hotkey();
        let fs = cfg.to_fullscreen_hotkey();
        let pin = cfg.to_pin_hotkey();

        manager
            .register(area)
            .expect("Default area hotkey (Win+Shift+A) failed to register");
        manager
            .register(fs)
            .expect("Default fullscreen hotkey (Win+Shift+X) failed to register");
        manager
            .register(pin)
            .expect("Default pin hotkey (Win+Shift+P) failed to register");

        let _ = manager.unregister(area);
        let _ = manager.unregister(fs);
        let _ = manager.unregister(pin);
    }
}
