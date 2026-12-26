//! Windows registry read helpers for Discord Canary Portable.

pub const APP_KEY: &str = "Software\\Discord\\Discord Canary Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Discord Canary Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Discord Canary Portable") },
        RegValue { name: "Version",     value: String::from("v2.9.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Discord Canary Portable") },
        RegValue { name: "Publisher",       value: String::from("Discord") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Discord Canary Portable\\uninstall.exe\"") },
    ]
}
