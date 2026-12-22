//! Windows registry read helpers for Soundtoys Little Filterfreak.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Little Filterfreak";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Little Filterfreak";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Little Filterfreak") },
        RegValue { name: "Version",     value: String::from("v3.1.26") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Little Filterfreak") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Little Filterfreak\\uninstall.exe\"") },
    ]
}
