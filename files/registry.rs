//! Windows registry read helpers for Madrona Labs Kaivo.

pub const APP_KEY: &str = "Software\\Madrona\\Madrona Labs Kaivo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Madrona Labs Kaivo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Madrona Labs Kaivo") },
        RegValue { name: "Version",     value: String::from("v2.1.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Madrona Labs Kaivo") },
        RegValue { name: "Publisher",       value: String::from("Madrona") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Madrona Labs Kaivo\\uninstall.exe\"") },
    ]
}
