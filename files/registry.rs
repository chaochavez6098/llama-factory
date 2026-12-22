//! Windows registry read helpers for Llama Factory.

pub const APP_KEY: &str = "Software\\Llama\\Llama Factory";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llama Factory";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llama Factory") },
        RegValue { name: "Version",     value: String::from("v3.7.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llama Factory") },
        RegValue { name: "Publisher",       value: String::from("Llama") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llama Factory\\uninstall.exe\"") },
    ]
}
