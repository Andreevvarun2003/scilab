//! Windows registry read helpers for Scilab.

pub const APP_KEY: &str = "Software\\Scilab\\Scilab";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scilab";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scilab") },
        RegValue { name: "Version",     value: String::from("v4.3.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scilab") },
        RegValue { name: "Publisher",       value: String::from("Scilab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scilab\\uninstall.exe\"") },
    ]
}
