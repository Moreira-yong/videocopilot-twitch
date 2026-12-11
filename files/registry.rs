//! Windows registry read helpers for Videocopilot Twitch.

pub const APP_KEY: &str = "Software\\Videocopilot\\Videocopilot Twitch";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videocopilot Twitch";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videocopilot Twitch") },
        RegValue { name: "Version",     value: String::from("v4.1.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videocopilot Twitch") },
        RegValue { name: "Publisher",       value: String::from("Videocopilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videocopilot Twitch\\uninstall.exe\"") },
    ]
}
