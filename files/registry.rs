//! Windows registry read helpers for Sdrangel.

pub const APP_KEY: &str = "Software\\Sdrangel\\Sdrangel";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sdrangel";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sdrangel") },
        RegValue { name: "Version",     value: String::from("v3.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sdrangel") },
        RegValue { name: "Publisher",       value: String::from("Sdrangel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sdrangel\\uninstall.exe\"") },
    ]
}
