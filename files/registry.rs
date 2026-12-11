//! Windows registry read helpers for Cycling 74 Max.

pub const APP_KEY: &str = "Software\\Cycling\\Cycling 74 Max";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cycling 74 Max";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cycling 74 Max") },
        RegValue { name: "Version",     value: String::from("v3.9.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cycling 74 Max") },
        RegValue { name: "Publisher",       value: String::from("Cycling") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cycling 74 Max\\uninstall.exe\"") },
    ]
}
