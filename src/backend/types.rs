use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Message {
    pub id: String,
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct MemoryEntry {
    pub id: String,
    pub content: String,
    pub timestamp: String,
    pub tags: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProfileData {
    pub name: String,
    pub bio: String,
    pub avatar_initials: String,
    pub avatar_image: Option<String>,
    pub created_at: String,
}

impl Default for ProfileData {
    fn default() -> Self {
        Self {
            name: "User".into(),
            bio: String::new(),
            avatar_initials: "U".into(),
            avatar_image: None,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub use_custom_api: bool,
    pub api_key: String,
    pub api_base_url: String,
    pub api_model: String,
    pub voice_enabled: bool,
    pub theme: String,
    pub custom_api_url: String,
    pub custom_api_key: String,
    pub is_portable: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            use_custom_api: false,
            api_key: String::new(),
            api_base_url: "https://api.openai.com/v1".into(),
            api_model: "gpt-4o".into(),
            voice_enabled: false,
            theme: "dark".into(),
            custom_api_url: String::new(),
            custom_api_key: String::new(),
            is_portable: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ConversationMeta {
    pub id: String,
    pub title: String,
    pub last_message: String,
    pub created_at: String,
    pub message_count: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NoteMeta {
    pub name: String,
    pub preview: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FileItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct StatusResponse {
    pub online: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SendMessageResponse {
    pub response: String,
    pub conversation_id: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct LlamaRequest {
    pub prompt: String,
    #[serde(rename = "n_predict")]
    pub n_predict: u32,
    pub temperature: f64,
    pub stop: Vec<String>,
    pub stream: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct LlamaResponse {
    pub content: String,
}
