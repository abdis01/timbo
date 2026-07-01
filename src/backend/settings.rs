use super::*;
use super::types::AppSettings;

pub fn load_settings() -> AppSettings {
    let path = settings_file();
    load_single(&path)
}

pub fn save_settings(settings: &AppSettings) -> bool {
    let path = settings_file();
    save_single(&path, settings)
}
