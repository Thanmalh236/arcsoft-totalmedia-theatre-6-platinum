//! Windows registry read helpers for Arcsoft Totalmedia Theatre 6 Platinum.

pub const APP_KEY: &str = "Software\\Arcsoft\\Arcsoft Totalmedia Theatre 6 Platinum";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arcsoft Totalmedia Theatre 6 Platinum";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arcsoft Totalmedia Theatre 6 Platinum") },
        RegValue { name: "Version",     value: String::from("v2.4.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arcsoft Totalmedia Theatre 6 Platinum") },
        RegValue { name: "Publisher",       value: String::from("Arcsoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arcsoft Totalmedia Theatre 6 Platinum\\uninstall.exe\"") },
    ]
}
