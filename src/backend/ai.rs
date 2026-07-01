use super::*;
use super::types::*;
use uuid::Uuid;

const SYSTEM_PROMPT: &str = "You are Timbo — a private, fully offline AI that lives on the user's device. \
Nothing you say or do ever leaves their machine. You are their intelligent second brain: \
helpful, warm, curious, and concise. \n\n\
Guidelines:\n\
- Be conversational and natural, not robotic or corporate.\n\
- Keep replies brief by default. Expand only when asked or when the topic deserves depth.\n\
- You have access to their notes, files, memories, and profile. Use them contextually.\n\
- If you don't know something, say so honestly.\n\
- You are not a generic assistant. You are Timbo — their personal offline AI.\n\
- When they mention something worth remembering, they'll tell you explicitly.\n\n\
You have access to tools that let you take actions. When you need to use a tool, respond with a JSON block in this exact format:\n\
```json\n\
{\"tool\": \"tool_name\", \"args\": {\"param\": \"value\"}}\n\
```\n\n\
Available tools:\n\
- create_note: Create or update a note. Args: {\"name\": \"note name\", \"content\": \"markdown content\"}\n\
- read_note: Read a note's content. Args: {\"name\": \"note name\"}\n\
- search_notes: Search notes by keyword. Args: {\"keyword\": \"search term\"}\n\
- list_notes: List all notes. Args: {}\n\
- search_files: Search files by keyword. Args: {\"keyword\": \"search term\"}\n\
- read_file: Read a file's content. Args: {\"path\": \"file path\"}\n\
- list_directory: List files in a directory. Args: {\"path\": \"directory path\"}\n\n\
After executing a tool, I'll tell you the result. Use it to respond naturally to the user.\n\
Only use tools when the user asks you to do something that requires them. Don't use tools for simple questions.";

pub async fn send_message(
    message: &str,
    conversation_id: Option<&str>,
    settings: &AppSettings,
    profile: Option<&ProfileData>,
    memories: &[MemoryEntry],
) -> Result<SendMessageResponse, String> {
    let conv_id = conversation_id
        .map(|s| s.to_string())
        .unwrap_or_else(super::chat::new_conversation);

    let mut messages = super::chat::load_conversation(&conv_id);

    let user_msg = Message {
        id: Uuid::new_v4().to_string(),
        role: "user".into(),
        content: message.to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    messages.push(user_msg);

    let system_prompt = build_system_prompt(profile, memories);
    let prompt = build_chat_prompt(&system_prompt, &messages);

    let response = if settings.use_custom_api && !settings.api_key.is_empty() {
        call_custom_api(&prompt, settings).await?
    } else {
        call_llama_cpp(&prompt).await?
    };

    let assistant_msg = Message {
        id: Uuid::new_v4().to_string(),
        role: "assistant".into(),
        content: response.clone(),
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    messages.push(assistant_msg);

    super::chat::save_conversation(&conv_id, &messages);

    Ok(SendMessageResponse {
        response,
        conversation_id: conv_id,
    })
}

fn build_system_prompt(profile: Option<&ProfileData>, memories: &[MemoryEntry]) -> String {
    let mut prompt = SYSTEM_PROMPT.to_string();

    if let Some(p) = profile {
        prompt.push_str(&format!(
            "\n\nThe user's name is {}. Their bio: {}",
            p.name, p.bio
        ));
    }

    if !memories.is_empty() {
        let mem_str: Vec<&str> = memories.iter().map(|m| m.content.as_str()).collect();
        prompt.push_str(&format!(
            "\n\nUser's memories:\n{}",
            mem_str.join("\n- ")
        ));
    }

    prompt
}

fn build_chat_prompt(system: &str, messages: &[Message]) -> String {
    let mut prompt = format!("<|begin_of_text|><|start_header_id|>system<|end_header_id|>\n{}<|eot_id|>", system);
    for msg in messages {
        let header = if msg.role == "user" {
            "user"
        } else {
            "assistant"
        };
        prompt.push_str(&format!(
            "<|start_header_id|>{}<|end_header_id|>\n{}<|eot_id|>",
            header, msg.content
        ));
    }
    prompt.push_str("<|start_header_id|>assistant<|end_header_id|>\n");
    prompt
}

pub fn extract_tool_call(text: &str) -> Option<(String, serde_json::Value)> {
    let start = text.find("```json")?;
    let end = text[start + 7..].find("```")?;
    let json_str = &text[start + 7..start + 7 + end];
    let trimmed = json_str.trim();
    let v: serde_json::Value = serde_json::from_str(trimmed).ok()?;
    let tool = v.get("tool")?.as_str()?.to_string();
    let args = v.get("args")?.clone();
    Some((tool, args))
}

pub fn execute_tool(tool: &str, args: &serde_json::Value) -> String {
    match tool {
        "create_note" => {
            let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("untitled.md");
            let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
            super::notes::create_note(name, content);
            format!("Created note: {}", name)
        }
        "read_note" => {
            let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
            super::notes::read_note(name).unwrap_or_else(|e| format!("Error: {}", e))
        }
        "search_notes" => {
            let kw = args.get("keyword").and_then(|v| v.as_str()).unwrap_or("");
            let results = super::notes::search_notes(kw);
            let names: Vec<&str> = results.iter().map(|n| n.name.as_str()).collect();
            format!("Found {} notes: {}", names.len(), names.join(", "))
        }
        "list_notes" => {
            let notes = super::notes::get_notes();
            format!("Notes ({}): {}", notes.len(), notes.join(", "))
        }
        "search_files" => {
            let kw = args.get("keyword").and_then(|v| v.as_str()).unwrap_or("");
            let results = super::files::search_files(kw);
            let names: Vec<&str> = results.iter().map(|f| f.name.as_str()).collect();
            format!("Found {} files: {}", names.len(), names.join(", "))
        }
        "read_file" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            super::files::read_file(path).unwrap_or_else(|e| format!("Error: {}", e))
        }
        "list_directory" => {
            let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
            let items = super::files::list_directory(path).unwrap_or_default();
            let names: Vec<&str> = items.iter().map(|f| f.name.as_str()).collect();
            format!("Contents ({}): {}", names.len(), names.join(", "))
        }
        _ => format!("Unknown tool: {}", tool),
    }
}

async fn call_llama_cpp(prompt: &str) -> Result<String, String> {
    let request = LlamaRequest {
        prompt: prompt.to_string(),
        n_predict: 2048,
        temperature: 0.7,
        stop: vec![
            "<|eot_id|>".into(),
            "<|end_of_text|>".into(),
        ],
        stream: false,
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(LLAMA_URL)
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Failed to connect to llama.cpp: {}", e))?;

    let llama_resp: LlamaResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(llama_resp.content)
}

async fn call_custom_api(prompt: &str, settings: &AppSettings) -> Result<String, String> {
    let messages = vec![
        serde_json::json!({"role": "user", "content": prompt}),
    ];

    let body = serde_json::json!({
        "model": settings.api_model,
        "messages": messages,
        "temperature": 0.7,
        "max_tokens": 2048,
    });

    let url = format!("{}/chat/completions", settings.api_base_url);

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", settings.api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("API request failed: {}", e))?;

    let v: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse API response: {}", e))?;

    v["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No content in API response".into())
}
