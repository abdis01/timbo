use super::*;
use super::types::NoteMeta;

pub fn get_notes() -> Vec<String> {
    let dir = notes_dir();
    if !Path::new(&dir).exists() {
        return Vec::new();
    }
    fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|ext| ext == "md" || ext == "txt")
                .unwrap_or(false)
        })
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

pub fn get_notes_meta() -> Vec<NoteMeta> {
    let dir = notes_dir();
    if !Path::new(&dir).exists() {
        return Vec::new();
    }
    fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|ext| ext == "md" || ext == "txt")
                .unwrap_or(false)
        })
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let content = fs::read_to_string(e.path()).ok()?;
            let preview = content
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .chars()
                .take(100)
                .collect();
            let size = e.metadata().ok()?.len();
            Some(NoteMeta {
                name,
                preview,
                size,
            })
        })
        .collect()
}

pub fn create_note(name: &str, content: &str) -> bool {
    let path = format!("{}/{}", notes_dir(), name);
    fs::write(&path, content).is_ok()
}

pub fn read_note(name: &str) -> Result<String, String> {
    let path = format!("{}/{}", notes_dir(), name);
    fs::read_to_string(&path).map_err(|e| format!("Failed to read note: {}", e))
}

pub fn delete_note(name: &str) -> bool {
    let path = format!("{}/{}", notes_dir(), name);
    fs::remove_file(&path).is_ok()
}

pub fn rename_note(old_name: &str, new_name: &str) -> bool {
    let old = format!("{}/{}", notes_dir(), old_name);
    let new = format!("{}/{}", notes_dir(), new_name);
    fs::rename(&old, &new).is_ok()
}

pub fn search_notes(keyword: &str) -> Vec<NoteMeta> {
    let kw = keyword.to_lowercase();
    get_notes_meta()
        .into_iter()
        .filter(|n| {
            n.name.to_lowercase().contains(&kw)
                || n.preview.to_lowercase().contains(&kw)
        })
        .collect()
}

pub fn ensure_exists() {
    let dir = notes_dir();
    if !Path::new(&dir).exists() {
        fs::create_dir_all(&dir).ok();
    }
}
