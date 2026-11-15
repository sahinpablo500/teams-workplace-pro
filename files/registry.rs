//! Windows registry read helpers for Teams Workplace Pro.

pub const APP_KEY: &str = "Software\\Teams\\Teams Workplace Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Teams Workplace Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Teams Workplace Pro") },
        RegValue { name: "Version",     value: String::from("v3.3.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Teams Workplace Pro") },
        RegValue { name: "Publisher",       value: String::from("Teams") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Teams Workplace Pro\\uninstall.exe\"") },
    ]
}
