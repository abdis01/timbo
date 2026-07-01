use super::*;
use super::types::FileItem;

pub fn list_directory(path: &str) -> Result<Vec<FileItem>, String> {
    let dir = Path::new(path);
    if !dir.exists() {
        return Err("Directory does not exist".into());
    }
    if !dir.is_dir() {
        return Err("Not a directory".into());
    }

    let mut items: Vec<FileItem> = fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory: {}", e))?
        .filter_map(|e| e.ok())
        .map(|e| {
            let metadata = e.metadata().ok();
            FileItem {
                name: e.file_name().to_string_lossy().to_string(),
                path: e.path().to_string_lossy().to_string(),
                is_dir: e.path().is_dir(),
                size: metadata.map(|m| m.len()).unwrap_or(0),
            }
        })
        .collect();

    items.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            b.is_dir.cmp(&a.is_dir)
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        }
    });

    Ok(items)
}

pub fn read_file(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))
}

pub fn create_file(path: &str, content: &str) -> Result<bool, String> {
    fs::write(path, content).map_err(|e| format!("Failed to create file: {}", e))?;
    Ok(true)
}

pub fn create_folder(path: &str) -> Result<bool, String> {
    fs::create_dir_all(path).map_err(|e| format!("Failed to create folder: {}", e))?;
    Ok(true)
}

pub fn delete_file(path: &str) -> Result<bool, String> {
    let p = Path::new(path);
    if p.is_dir() {
        fs::remove_dir_all(path).map_err(|e| format!("Failed to delete folder: {}", e))?;
    } else {
        fs::remove_file(path).map_err(|e| format!("Failed to delete file: {}", e))?;
    }
    Ok(true)
}

pub fn delete_folder(path: &str) -> Result<bool, String> {
    fs::remove_dir_all(path).map_err(|e| format!("Failed to delete folder: {}", e))?;
    Ok(true)
}

pub fn rename_item(path: &str, new_name: &str) -> Result<bool, String> {
    let p = Path::new(path);
    let parent = p.parent().ok_or("No parent directory")?;
    let new_path = parent.join(new_name);
    fs::rename(path, new_path).map_err(|e| format!("Failed to rename: {}", e))?;
    Ok(true)
}

pub fn move_file(path: &str, destination: &str) -> Result<bool, String> {
    fs::rename(path, destination).map_err(|e| format!("Failed to move file: {}", e))?;
    Ok(true)
}

pub fn copy_file(path: &str, destination: &str) -> Result<bool, String> {
    fs::copy(path, destination).map_err(|e| format!("Failed to copy file: {}", e))?;
    Ok(true)
}

pub fn search_files(keyword: &str) -> Vec<FileItem> {
    let kw = keyword.to_lowercase();
    let notes = super::notes::get_notes_meta();
    notes
        .into_iter()
        .filter(|n| n.name.to_lowercase().contains(&kw))
        .map(|n| FileItem {
            name: n.name.clone(),
            path: format!("{}/{}", super::notes_dir(), n.name),
            is_dir: false,
            size: n.size,
        })
        .collect()
}

pub fn path_exists(path: &str) -> bool {
    Path::new(path).exists()
}

pub fn get_home_dir() -> Result<String, String> {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| "Could not determine home directory".into())
}

pub fn open_with_system_app(path: &str) -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open: {}", e))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open: {}", e))?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", path])
            .spawn()
            .map_err(|e| format!("Failed to open: {}", e))?;
    }
    Ok(true)
}
