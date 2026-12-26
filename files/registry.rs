//! Windows registry read helpers for Softperfect World Time Pro.

pub const APP_KEY: &str = "Software\\Softperfect\\Softperfect World Time Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softperfect World Time Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softperfect World Time Pro") },
        RegValue { name: "Version",     value: String::from("v3.0.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softperfect World Time Pro") },
        RegValue { name: "Publisher",       value: String::from("Softperfect") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softperfect World Time Pro\\uninstall.exe\"") },
    ]
}
