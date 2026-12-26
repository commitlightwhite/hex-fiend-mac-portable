//! Windows registry read helpers for Hex Fiend Mac Portable.

pub const APP_KEY: &str = "Software\\Hex\\Hex Fiend Mac Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hex Fiend Mac Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hex Fiend Mac Portable") },
        RegValue { name: "Version",     value: String::from("v3.2.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hex Fiend Mac Portable") },
        RegValue { name: "Publisher",       value: String::from("Hex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hex Fiend Mac Portable\\uninstall.exe\"") },
    ]
}
