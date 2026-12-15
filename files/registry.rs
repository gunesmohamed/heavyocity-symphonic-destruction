//! Windows registry read helpers for Heavyocity Symphonic Destruction.

pub const APP_KEY: &str = "Software\\Heavyocity\\Heavyocity Symphonic Destruction";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Heavyocity Symphonic Destruction";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Heavyocity Symphonic Destruction") },
        RegValue { name: "Version",     value: String::from("v3.2.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Heavyocity Symphonic Destruction") },
        RegValue { name: "Publisher",       value: String::from("Heavyocity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Heavyocity Symphonic Destruction\\uninstall.exe\"") },
    ]
}
