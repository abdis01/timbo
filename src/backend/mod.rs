pub mod types;
pub mod notes;
pub mod chat;
pub mod ai;
pub mod files;
pub mod settings;
pub mod profile;

use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::sync::{Mutex, OnceLock};
use serde::Serialize;

const LLAMA_URL: &str = "http://localhost:8080/completion";

fn llama_server_path() -> String {
    std::env::var("TIMBO_LLAMA_SERVER")
        .unwrap_or_else(|_| "/home/abdi/Desktop/llama-b9770-bin-ubuntu-x64/llama-b9770/llama-server".into())
}

fn llama_model_path() -> String {
    std::env::var("TIMBO_LLAMA_MODEL")
        .unwrap_or_else(|_| "/home/abdi/Desktop/llama-b9770-bin-ubuntu-x64/llama-b9770/models/llama-3.2-3b.gguf".into())
}

fn llama_lib_path() -> String {
    std::env::var("TIMBO_LLAMA_LIB")
        .unwrap_or_else(|_| "/home/abdi/Desktop/llama-b9770-bin-ubuntu-x64/llama-b9770".into())
}

static LLAMA_CHILD: OnceLock<Mutex<Option<Child>>> = OnceLock::new();

static BASE_PATH: OnceLock<String> = OnceLock::new();

pub fn base_path() -> &'static str {
    BASE_PATH.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .or_else(|| std::env::current_dir().ok())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string())
    })
}

pub fn notes_dir() -> String {
    format!("{}/data/notes", base_path())
}

pub fn history_file() -> String {
    format!("{}/data/chats/chat.json", base_path())
}

pub fn memory_file() -> String {
    format!("{}/data/memory/memory.json", base_path())
}

pub fn profile_file() -> String {
    format!("{}/data/profile/profile.json", base_path())
}

pub fn settings_file() -> String {
    format!("{}/data/settings/settings.json", base_path())
}

pub fn conversation_path(id: &str) -> String {
    format!("{}/data/chats/{}.json", base_path(), id)
}

pub fn data_dirs() -> Vec<String> {
    vec![
        format!("{}/data", base_path()),
        format!("{}/data/chats", base_path()),
        format!("{}/data/memory", base_path()),
        format!("{}/data/notes", base_path()),
        format!("{}/data/projects", base_path()),
        format!("{}/data/profile", base_path()),
        format!("{}/data/settings", base_path()),
    ]
}

pub fn check_llama_health() -> bool {
    std::net::TcpStream::connect_timeout(
        &"127.0.0.1:8080".parse().unwrap(),
        std::time::Duration::from_secs(2),
    )
    .is_ok()
}

pub fn start_llama_server() {
    if check_llama_health() {
        println!("llama.cpp already running");
        return;
    }

    let server = llama_server_path();
    let model = llama_model_path();
    let lib = llama_lib_path();

    if !Path::new(&server).exists() || !Path::new(&model).exists() {
        println!("llama.cpp or model not found at expected paths");
        return;
    }

    let child = Command::new(&server)
        .arg("-m")
        .arg(&model)
        .arg("--port")
        .arg("8080")
        .arg("--ctx-size")
        .arg("2048")
        .arg("-t")
        .arg("4")
        .arg("--log-disable")
        .env("LD_LIBRARY_PATH", &lib)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    match child {
        Ok(c) => {
            let slot = LLAMA_CHILD.get_or_init(|| Mutex::new(None));
            *slot.lock().unwrap() = Some(c);
            println!("llama.cpp server started");
        }
        Err(e) => {
            println!("Failed to start llama.cpp: {}", e);
        }
    }
}

pub fn ensure_llama_running() {
    if !check_llama_health() {
        start_llama_server();
    }
}

pub fn ensure_dirs() {
    for dir in &data_dirs() {
        fs::create_dir_all(dir).ok();
    }
}

pub fn load_json<T: serde::de::DeserializeOwned>(path: &str) -> Vec<T> {
    if !Path::new(path).exists() {
        return Vec::new();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

pub fn save_json<T: Serialize>(path: &str, data: &[T]) -> bool {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        fs::write(path, json).is_ok()
    } else {
        false
    }
}

pub fn load_single<T: serde::de::DeserializeOwned + Default>(path: &str) -> T {
    if !Path::new(path).exists() {
        return T::default();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

pub fn save_single<T: Serialize>(path: &str, data: &T) -> bool {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        fs::write(path, json).is_ok()
    } else {
        false
    }
}

pub fn window_state_file() -> String {
    format!("{}/data/window.json", base_path())
}

#[derive(serde::Serialize, serde::Deserialize, Default, Clone)]
pub struct WindowState {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub maximized: Option<bool>,
}

pub fn save_window_state(state: &WindowState) {
    save_single(&window_state_file(), state);
}

pub fn load_window_state() -> WindowState {
    load_single(&window_state_file())
}
