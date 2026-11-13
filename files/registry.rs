//! Windows registry read helpers for Endnote 21.

pub const APP_KEY: &str = "Software\\Endnote\\Endnote 21";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Endnote 21";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Endnote 21") },
        RegValue { name: "Version",     value: String::from("v3.5.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Endnote 21") },
        RegValue { name: "Publisher",       value: String::from("Endnote") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Endnote 21\\uninstall.exe\"") },
    ]
}
