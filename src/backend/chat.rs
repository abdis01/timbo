use super::*;
use super::types::*;

pub fn list_conversations() -> Vec<ConversationMeta> {
    let dir = format!("{}/data/chats", base_path());
    if !Path::new(&dir).exists() {
        return Vec::new();
    }

    let mut convs: Vec<ConversationMeta> = fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|ext| ext == "json")
                .unwrap_or(false)
        })
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with("chat_") && name != "chat.json"
        })
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let id = name.trim_end_matches(".json").to_string();
            let content = fs::read_to_string(e.path()).ok()?;
            let messages: Vec<Message> = serde_json::from_str(&content).ok()?;
            let title = if let Some(first) = messages.first() {
                first.content.chars().take(50).collect()
            } else {
                "New Chat".into()
            };
            let last_message = messages
                .last()
                .map(|m| m.content.chars().take(80).collect())
                .unwrap_or_default();
            let created_at = e.metadata().ok()?.modified().ok()?;
            let created_at: String = format!("{:?}", created_at);
            let message_count = messages.len() as u32;
            Some(ConversationMeta {
                id,
                title,
                last_message,
                created_at,
                message_count,
            })
        })
        .collect();

    convs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    convs
}

pub fn load_conversation(id: &str) -> Vec<Message> {
    let path = conversation_path(id);
    fs::read_to_string(&path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

pub fn new_conversation() -> String {
    let id = format!(
        "chat_{}",
        chrono::Utc::now().format("%Y%m%d_%H%M%S_%3f")
    );
    let path = conversation_path(&id);
    fs::write(&path, "[]").ok();
    id
}

pub fn save_conversation(id: &str, messages: &[Message]) -> bool {
    let path = conversation_path(id);
    save_json(&path, messages)
}

pub fn delete_conversation(id: &str) -> bool {
    let path = conversation_path(id);
    fs::remove_file(&path).is_ok()
}

pub fn load_history() -> Vec<Message> {
    let path = history_file();
    load_json(&path)
}

pub fn save_history(messages: &[Message]) -> bool {
    let path = history_file();
    save_json(&path, messages)
}
