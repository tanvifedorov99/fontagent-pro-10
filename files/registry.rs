//! Windows registry read helpers for Fontagent Pro 10.

pub const APP_KEY: &str = "Software\\Fontagent\\Fontagent Pro 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontagent Pro 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontagent Pro 10") },
        RegValue { name: "Version",     value: String::from("v1.2.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontagent Pro 10") },
        RegValue { name: "Publisher",       value: String::from("Fontagent") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontagent Pro 10\\uninstall.exe\"") },
    ]
}
