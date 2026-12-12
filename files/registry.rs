//! Windows registry read helpers for Sage 50.

pub const APP_KEY: &str = "Software\\Sage\\Sage 50";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sage 50";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sage 50") },
        RegValue { name: "Version",     value: String::from("v2.0.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sage 50") },
        RegValue { name: "Publisher",       value: String::from("Sage") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sage 50\\uninstall.exe\"") },
    ]
}
