//! Windows registry read helpers for Softube Abbey Road Studio Three.

pub const APP_KEY: &str = "Software\\Softube\\Softube Abbey Road Studio Three";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Abbey Road Studio Three";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Abbey Road Studio Three") },
        RegValue { name: "Version",     value: String::from("v1.6.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Abbey Road Studio Three") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Abbey Road Studio Three\\uninstall.exe\"") },
    ]
}
