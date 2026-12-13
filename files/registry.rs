//! Windows registry read helpers for Sonic Academy Ana 2.

pub const APP_KEY: &str = "Software\\Sonic\\Sonic Academy Ana 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sonic Academy Ana 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sonic Academy Ana 2") },
        RegValue { name: "Version",     value: String::from("v1.4.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sonic Academy Ana 2") },
        RegValue { name: "Publisher",       value: String::from("Sonic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sonic Academy Ana 2\\uninstall.exe\"") },
    ]
}
