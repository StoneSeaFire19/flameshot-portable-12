//! Windows registry read helpers for Flameshot Portable 12.

pub const APP_KEY: &str = "Software\\Flameshot\\Flameshot Portable 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Flameshot Portable 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Flameshot Portable 12") },
        RegValue { name: "Version",     value: String::from("v1.3.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Flameshot Portable 12") },
        RegValue { name: "Publisher",       value: String::from("Flameshot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Flameshot Portable 12\\uninstall.exe\"") },
    ]
}
