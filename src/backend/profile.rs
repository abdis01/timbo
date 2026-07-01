use super::*;
use super::types::{MemoryEntry, ProfileData};
use uuid::Uuid;

pub fn load_profile() -> Option<ProfileData> {
    let path = profile_file();
    if Path::new(&path).exists() {
        Some(load_single(&path))
    } else {
        None
    }
}

pub fn save_profile(profile: &ProfileData) -> bool {
    let path = profile_file();
    save_single(&path, profile)
}

pub fn profile_exists() -> bool {
    Path::new(&profile_file()).exists()
}

pub fn get_memories() -> Vec<MemoryEntry> {
    let path = memory_file();
    load_json(&path)
}

pub fn save_memory(content: &str) -> bool {
    let mut memories = get_memories();

    // Deduplicate by content
    if memories.iter().any(|m| m.content == content) {
        return true;
    }

    let entry = MemoryEntry {
        id: Uuid::new_v4().to_string(),
        content: content.to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        tags: Vec::new(),
    };

    memories.push(entry);

    // Keep max 100 memories
    if memories.len() > 100 {
        memories = memories.split_off(memories.len() - 100);
    }

    let path = memory_file();
    save_json(&path, &memories)
}
