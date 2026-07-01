#![allow(dead_code)]

mod backend;

use backend::types::*;
use slint::{Model, ModelRc, VecModel};
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

slint::include_modules!();

fn derive_title(title: &str, content: &str) -> String {
    if title.is_empty() || title == "untitled.md" {
        if let Some(first_line) = content.lines().find(|l| !l.trim().is_empty()) {
            let t = first_line
                .trim()
                .trim_start_matches("# ")
                .trim_start_matches("## ")
                .trim_start_matches("### ");
            let t = if t.len() > 40 {
                format!("{}...", &t[..40])
            } else {
                t.to_string()
            };
            format!("{}.md", t)
        } else {
            "untitled.md".to_string()
        }
    } else {
        title.to_string()
    }
}

fn main() -> Result<(), slint::PlatformError> {
    backend::ensure_dirs();

    // Kick off llama.cpp in background (non-blocking)
    backend::start_llama_server();

    let window = MainWindow::new()?;

    // Load initial state
    let settings = backend::settings::load_settings();
    let profile = backend::profile::load_profile().unwrap_or_default();
    let notes_meta = backend::notes::get_notes_meta();
    let conversations = backend::chat::list_conversations();
    let ai_online = false;

    println!(
        "Timbo initialized (llama.cpp: {})",
        if ai_online { "online" } else { "offline" }
    );

    window.set_ai_online(ai_online);
    window.set_profile_name(profile.name.clone().into());
    window.set_profile_initials(profile.avatar_initials.clone().into());
    window.set_theme_mode(settings.theme.clone().into());
    window.set_is_portable(settings.is_portable);
    window.set_use_local_ai(!settings.use_custom_api);
    if let Some(ref img_path) = profile.avatar_image {
        if let Ok(img) = slint::Image::load_from_path(&std::path::Path::new(img_path)) {
            window.set_avatar_image(img);
            window.set_has_avatar(true);
        }
    }
    apply_theme(&window, &settings.theme);

    // Theme changed
    {
        let window_weak = window.as_weak();
        window.on_theme_changed(move |mode| {
            if let Some(w) = window_weak.upgrade() {
                let mode_str = mode.to_string();
                apply_theme(&w, &mode_str);
                w.set_theme_mode(mode_str.as_str().into());
                let mut s = backend::settings::load_settings();
                s.theme = mode_str;
                backend::settings::save_settings(&s);
            }
        });
    }

    // Save settings - properly updates all in-memory state AND persists to disk
    {
        let window_weak = window.as_weak();
        window.on_save_settings(move |name, use_local, url, key, portable| {
            if let Some(w) = window_weak.upgrade() {
                w.set_profile_name(name.to_string().into());
                w.set_use_local_ai(use_local);
                w.set_custom_api_url(url.to_string().into());
                w.set_custom_api_key(key.to_string().into());
                w.set_is_portable(portable);

                let mut s = backend::settings::load_settings();
                s.use_custom_api = !use_local;
                s.custom_api_url = url.to_string();
                s.custom_api_key = key.to_string();
                s.is_portable = portable;
                backend::settings::save_settings(&s);

                let mut p = backend::profile::load_profile().unwrap_or_default();
                p.name = name.to_string();
                let name_str = name.to_string();
                if !name_str.is_empty() {
                    let initials: String = name_str.split_whitespace()
                        .filter_map(|w| w.chars().next())
                        .take(2)
                        .collect();
                    p.avatar_initials = initials.to_uppercase();
                    w.set_profile_initials(initials.to_uppercase().into());
                }
                backend::profile::save_profile(&p);

                w.set_settings_save_status("Saved!".into());
                let w2 = window_weak.clone();
                let feedback_timer = slint::Timer::default();
                feedback_timer.start(
                    slint::TimerMode::SingleShot,
                    std::time::Duration::from_secs(2),
                    move || {
                        if let Some(w) = w2.upgrade() {
                            w.set_settings_save_status("".into());
                        }
                    },
                );
            }
        });
    }

    // Populate sidebar lists
    let notes_model: VecModel<UiNote> = notes_meta
        .iter()
        .map(|n| UiNote {
            id: "".into(),
            name: n.name.clone().into(),
            content: "".into(),
        })
        .collect();
    window.set_notes_list(ModelRc::from(Rc::new(notes_model)));

    let chat_model: VecModel<UiChat> = conversations
        .iter()
        .map(|c| UiChat {
            id: c.id.clone().into(),
            title: c.title.clone().into(),
        })
        .collect();
    window.set_chat_list(ModelRc::from(Rc::new(chat_model)));

    let current_state = Arc::new(Mutex::new(CurrentState {
        current_note: None,
        current_conversation: None,
        notes: notes_meta,
        conversations,
    }));

    // Window controls
    {
        let window_weak = window.as_weak();
        window.on_minimize_window(move || {
            if let Some(w) = window_weak.upgrade() {
                w.window().set_minimized(true);
            }
        });
    }
    {
        window.on_maximize_window(move || {});
    }

    // Avatar chooser
    {
        let window_weak = window.as_weak();
        window.on_choose_avatar(move || {
            if let Some(w) = window_weak.upgrade() {
                let output = std::process::Command::new("zenity")
                    .args(["--file-selection", "--title=Choose Profile Picture", "--file-filter=Images (*.png *.jpg *.jpeg *.webp)"])
                    .output()
                    .ok();
                let path = output
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                if let Some(ref p) = path {
                    if let Ok(img) = slint::Image::load_from_path(std::path::Path::new(p)) {
                        w.set_avatar_image(img);
                        w.set_has_avatar(true);
                        let mut profile = backend::profile::load_profile().unwrap_or_default();
                        profile.avatar_image = Some(p.clone());
                        let name = profile.name.clone();
                        if !name.is_empty() {
                            let initials: String = name.split_whitespace()
                                .filter_map(|w| w.chars().next())
                                .take(2)
                                .collect();
                            profile.avatar_initials = initials.to_uppercase();
                            w.set_profile_initials(initials.to_uppercase().into());
                        }
                        backend::profile::save_profile(&profile);
                    }
                }
            }
        });
    }

    // Auto-save debounce timer
    let auto_save_timer = Rc::new(slint::Timer::default());

    // Title edited — update MainWindow property (propagates via binding to Editor) + auto-save
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        let timer = auto_save_timer.clone();
        window.on_title_edited(move |new_title| {
            if let Some(w) = window_weak.upgrade() {
                w.set_note_title(new_title.to_string().into());
            }
            let w2 = window_weak.clone();
            let s2 = state.clone();
            timer.stop();
            timer.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_secs(2),
                move || {
                    if let Some(w) = w2.upgrade() {
                        let title_str = w.get_note_title().to_string();
                        let content = w.get_note_content().to_string();
                        let final_title = derive_title(&title_str, &content);
                        backend::notes::create_note(&final_title, &content);
                        let meta = backend::notes::get_notes_meta();
                        let model: VecModel<UiNote> = meta
                            .iter()
                            .map(|n| UiNote {
                                id: "".into(),
                                name: n.name.clone().into(),
                                content: "".into(),
                            })
                            .collect();
                        w.set_notes_list(ModelRc::from(Rc::new(model)));
                        s2.lock().unwrap().notes = meta;
                        if title_str.ends_with(".md") || title_str.is_empty() {
                            w.set_note_title(final_title.into());
                        }
                        w.set_saved_status("Saved".into());
                    }
                },
            );
        });
    }

    // Content edited — update MainWindow property + auto-save after typing stops
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        let timer = auto_save_timer.clone();
        window.on_content_edited(move |new_content| {
            if let Some(w) = window_weak.upgrade() {
                w.set_note_content(new_content.to_string().into());
            }
            let w2 = window_weak.clone();
            let s2 = state.clone();
            timer.stop();
            timer.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_secs(2),
                move || {
                    if let Some(w) = w2.upgrade() {
                        let title = w.get_note_title().to_string();
                        let content = w.get_note_content().to_string();
                        let final_title = derive_title(&title, &content);
                        backend::notes::create_note(&final_title, &content);
                        let meta = backend::notes::get_notes_meta();
                        let model: VecModel<UiNote> = meta
                            .iter()
                            .map(|n| UiNote {
                                id: "".into(),
                                name: n.name.clone().into(),
                                content: "".into(),
                            })
                            .collect();
                        w.set_notes_list(ModelRc::from(Rc::new(model)));
                        s2.lock().unwrap().notes = meta;
                        if title.ends_with(".md") || title.is_empty() {
                            w.set_note_title(final_title.into());
                        }
                        w.set_saved_status("Saved".into());
                    }
                },
            );
        });
    }

    // Select note
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        let stop_timer = auto_save_timer.clone();
        window.on_select_note(move |name, _idx| {
            // Save current note before switching
            if let Some(w) = window_weak.upgrade() {
                let current = state.lock().unwrap().current_note.clone();
                if current.is_some() && w.get_note_content().to_string() != "" {
                    let title = w.get_note_title().to_string();
                    let content = w.get_note_content().to_string();
                    let final_title = derive_title(&title, &content);
                    backend::notes::create_note(&final_title, &content);
                }
            }
            stop_timer.stop();
            let name_str = name.to_string();
            let content = backend::notes::read_note(&name_str).unwrap_or_default();
            if let Some(w) = window_weak.upgrade() {
                w.set_note_title(name);
                w.set_note_content(slint::SharedString::from(content.as_str()));
                w.set_note_version(w.get_note_version() + 1);
                w.set_saved_status("".into());
                w.set_current_view("notes".into());
                state.lock().unwrap().current_note = Some(name_str);
            }
        });
    }

    // Save note
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        window.on_save_note(move |title, content| {
            let title_str = title.to_string();
            let content_str = content.to_string();
            let final_title = derive_title(&title_str, &content_str);
            backend::notes::create_note(&final_title, &content_str);
            if let Some(w) = window_weak.upgrade() {
                if title_str.ends_with(".md") || title_str.is_empty() {
                    w.set_note_title(final_title.clone().into());
                }
                let meta = backend::notes::get_notes_meta();
                let model: VecModel<UiNote> = meta
                    .iter()
                    .map(|n| UiNote {
                        id: "".into(),
                        name: n.name.clone().into(),
                        content: "".into(),
                    })
                    .collect();
                w.set_notes_list(ModelRc::from(Rc::new(model)));
                state.lock().unwrap().notes = meta;
                w.set_saved_status("Saved".into());
            }
        });
    }

    // Create note
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        let stop_timer = auto_save_timer.clone();
        window.on_create_note_request(move || {
            // Save current note before creating new one
            if let Some(w) = window_weak.upgrade() {
                let current = state.lock().unwrap().current_note.clone();
                if current.is_some() && w.get_note_content().to_string() != "" {
                    let title = w.get_note_title().to_string();
                    let content = w.get_note_content().to_string();
                    let final_title = derive_title(&title, &content);
                    backend::notes::create_note(&final_title, &content);
                }
            }
            stop_timer.stop();
            let name = "untitled.md".to_string();
            backend::notes::create_note(&name, "");
            let meta = backend::notes::get_notes_meta();
            if let Some(w) = window_weak.upgrade() {
                let model: VecModel<UiNote> = meta
                    .iter()
                    .map(|n| UiNote {
                        id: "".into(),
                        name: n.name.clone().into(),
                        content: "".into(),
                    })
                    .collect();
                w.set_notes_list(ModelRc::from(Rc::new(model)));
                w.set_note_title(name.clone().into());
                w.set_note_content("".into());
                w.set_note_version(w.get_note_version() + 1);
                w.set_saved_status("".into());
                w.set_current_view("notes".into());
                state.lock().unwrap().current_note = Some(name);
                state.lock().unwrap().notes = meta;
            }
        });
    }

    // Chat
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        window.on_select_chat(move |id, _idx| {
            let id_str = id.to_string();
            let messages = backend::chat::load_conversation(&id_str);
            if let Some(w) = window_weak.upgrade() {
                let model: VecModel<UiMessage> = messages
                    .iter()
                    .map(|m| UiMessage {
                        is_user: m.role == "user",
                        content: m.content.clone().into(),
                        timestamp: m.timestamp.clone().into(),
                    })
                    .collect();
                w.set_messages(ModelRc::from(Rc::new(model)));
                w.set_current_view("chat".into());
                state.lock().unwrap().current_conversation = Some(id_str);
            }
        });
    }
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        window.on_new_chat(move || {
            let id = backend::chat::new_conversation();
            let conversations = backend::chat::list_conversations();
            if let Some(w) = window_weak.upgrade() {
                let model: VecModel<UiChat> = conversations
                    .iter()
                    .map(|c| UiChat {
                        id: c.id.clone().into(),
                        title: c.title.clone().into(),
                    })
                    .collect();
                w.set_chat_list(ModelRc::from(Rc::new(model)));
                w.set_messages(ModelRc::default());
                w.set_current_view("chat".into());
                state.lock().unwrap().current_conversation = Some(id);
                state.lock().unwrap().conversations = conversations;
            }
        });
    }
    {
        let window_weak = window.as_weak();
        let state = current_state.clone();
        window.on_send_message(move |text| {
            let text_str = text.to_string();
            let conv_id = state.lock().unwrap().current_conversation.clone();
            let settings = backend::settings::load_settings();
            let profile = backend::profile::load_profile();
            let memories = backend::profile::get_memories();

            // Add user message optimistically
            if let Some(w) = window_weak.upgrade() {
                w.set_chat_message("".into());
                let mut messages: Vec<UiMessage> = w.get_messages().iter().collect();
                messages.push(UiMessage {
                    is_user: true,
                    content: text.clone(),
                    timestamp: chrono::Utc::now().format("%H:%M").to_string().into(),
                });
                let model: VecModel<UiMessage> = messages.into_iter().collect();
                w.set_messages(ModelRc::from(Rc::new(model)));
                w.set_ai_thinking(true);
            }

            let window_weak2 = window_weak.clone();
            let state2 = state.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                let result = rt.block_on(backend::ai::send_message(
                    &text_str,
                    conv_id.as_deref(),
                    &settings,
                    profile.as_ref(),
                    &memories,
                ));

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(w) = window_weak2.upgrade() {
                        w.set_ai_thinking(false);
                        match result {
                            Ok(resp) => {
                                if state2.lock().unwrap().current_conversation.is_none() {
                                    state2.lock().unwrap().current_conversation =
                                        Some(resp.conversation_id.clone());
                                    let convs = backend::chat::list_conversations();
                                    let model: VecModel<UiChat> = convs
                                        .iter()
                                        .map(|c| UiChat {
                                            id: c.id.clone().into(),
                                            title: c.title.clone().into(),
                                        })
                                        .collect();
                                    w.set_chat_list(ModelRc::from(Rc::new(model)));
                                    state2.lock().unwrap().conversations = convs;
                                }

                                let mut messages: Vec<UiMessage> =
                                    w.get_messages().iter().collect();
                                messages.push(UiMessage {
                                    is_user: false,
                                    content: resp.response.into(),
                                    timestamp: chrono::Utc::now()
                                        .format("%H:%M")
                                        .to_string()
                                        .into(),
                                });
                                let model: VecModel<UiMessage> =
                                    messages.into_iter().collect();
                                w.set_messages(ModelRc::from(Rc::new(model)));
                            }
                            Err(e) => {
                                let mut messages: Vec<UiMessage> =
                                    w.get_messages().iter().collect();
                                messages.push(UiMessage {
                                    is_user: false,
                                    content: format!("Error: {}", e).into(),
                                    timestamp: chrono::Utc::now()
                                        .format("%H:%M")
                                        .to_string()
                                        .into(),
                                });
                                let model: VecModel<UiMessage> =
                                    messages.into_iter().collect();
                                w.set_messages(ModelRc::from(Rc::new(model)));
                            }
                        }
                    }
                });
            });
        });
    }

    // File Manager
    {
        let window_weak = window.as_weak();
        window.on_navigate_to(move |path| {
            let path_str = path.to_string();
            let items = backend::files::list_directory(&path_str).unwrap_or_default();
            if let Some(w) = window_weak.upgrade() {
                let model: VecModel<FileEntry> = items
                    .iter()
                    .map(|f| FileEntry {
                        name: f.name.clone().into(),
                        path: f.path.clone().into(),
                        is_dir: f.is_dir,
                    })
                    .collect();
                w.set_files(ModelRc::from(Rc::new(model)));
                w.set_current_path(path);
            }
        });
    }
    {
        let window_weak = window.as_weak();
        window.on_go_back(move || {
            if let Some(w) = window_weak.upgrade() {
                let current = w.get_current_path().to_string();
                if let Some(parent) = Path::new(&current).parent() {
                    let parent_str = parent.to_string_lossy().to_string();
                    let items = backend::files::list_directory(&parent_str).unwrap_or_default();
                    let model: VecModel<FileEntry> = items
                        .iter()
                        .map(|f| FileEntry {
                            name: f.name.clone().into(),
                            path: f.path.clone().into(),
                            is_dir: f.is_dir,
                        })
                        .collect();
                    w.set_files(ModelRc::from(Rc::new(model)));
                    w.set_current_path(parent_str.into());
                }
            }
        });
    }
    {
        let window_weak = window.as_weak();
        window.on_go_home(move || {
            if let Some(w) = window_weak.upgrade() {
                let home = backend::files::get_home_dir().unwrap_or_else(|_| ".".to_string());
                let items = backend::files::list_directory(&home).unwrap_or_default();
                let model: VecModel<FileEntry> = items
                    .iter()
                    .map(|f| FileEntry {
                        name: f.name.clone().into(),
                        path: f.path.clone().into(),
                        is_dir: f.is_dir,
                    })
                    .collect();
                w.set_files(ModelRc::from(Rc::new(model)));
                w.set_current_path(home.into());
                w.set_current_view("files".into());
            }
        });
    }
    {
        let window_weak = window.as_weak();
        window.on_refresh_files(move || {
            if let Some(w) = window_weak.upgrade() {
                let current = w.get_current_path().to_string();
                let items = backend::files::list_directory(&current).unwrap_or_default();
                let model: VecModel<FileEntry> = items
                    .iter()
                    .map(|f| FileEntry {
                        name: f.name.clone().into(),
                        path: f.path.clone().into(),
                        is_dir: f.is_dir,
                    })
                    .collect();
                w.set_files(ModelRc::from(Rc::new(model)));
            }
        });
    }
    {
        window.on_open_file(move |path| {
            backend::files::open_with_system_app(&path.to_string()).ok();
        });
    }

    // Navigation
    {
        let window_weak = window.as_weak();
        window.on_open_settings(move || {
            if let Some(w) = window_weak.upgrade() {
                w.set_current_view("settings".into());
            }
        });
    }
    {
        let window_weak = window.as_weak();
        window.on_open_files(move || {
            if let Some(w) = window_weak.upgrade() {
                let current = w.get_current_path().to_string();
                if current.is_empty() {
                    let home =
                        backend::files::get_home_dir().unwrap_or_else(|_| ".".to_string());
                    let items = backend::files::list_directory(&home).unwrap_or_default();
                    let model: VecModel<FileEntry> = items
                        .iter()
                        .map(|f| FileEntry {
                            name: f.name.clone().into(),
                            path: f.path.clone().into(),
                            is_dir: f.is_dir,
                        })
                        .collect();
                    w.set_files(ModelRc::from(Rc::new(model)));
                    w.set_current_path(home.into());
                }
                w.set_current_view("files".into());
            }
        });
    }

    // Search
    {
        let window_weak = window.as_weak();
        window.on_query_changed(move |query| {
            let q = query.to_string();
            if q.is_empty() {
                if let Some(w) = window_weak.upgrade() {
                    let empty: VecModel<SearchResult> = VecModel::default();
                    w.set_search_results(ModelRc::from(Rc::new(empty)));
                }
                return;
            }
            let notes = backend::notes::search_notes(&q);
            let results: Vec<SearchResult> = notes
                .iter()
                .map(|n| SearchResult {
                    id: n.name.clone().into(),
                    title: n.name.clone().into(),
                    description: n.preview.clone().into(),
                })
                .collect();
            if let Some(w) = window_weak.upgrade() {
                let model: VecModel<SearchResult> = results.into_iter().collect();
                w.set_search_results(ModelRc::from(Rc::new(model)));
            }
        });
    }

    // Status polling timer
    {
        let window_weak = window.as_weak();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(30),
            move || {
                if let Some(w) = window_weak.upgrade() {
                    backend::ensure_llama_running();
                    let online = backend::check_llama_health();
                    w.set_ai_online(online);
                }
            },
        );
    }

    // Restore window state
    {
        let state = backend::load_window_state();
        let w = window.as_weak();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            std::time::Duration::from_millis(100),
            move || {
                if let Some(w) = w.upgrade() {
                    if let Some(max) = state.maximized {
                        if max {
                            w.window().set_maximized(true);
                        }
                    }
                    if let (Some(x), Some(y)) = (state.x, state.y) {
                        w.window().set_position(slint::PhysicalPosition::new(x, y));
                    }
                    if let (Some(w_), Some(h_)) = (state.width, state.height) {
                        if w_ > 0.0 && h_ > 0.0 {
                            w.window().set_size(slint::PhysicalSize::new(w_ as u32, h_ as u32));
                        }
                    }
                }
            },
        );
    }

    // Save window state on close
    {
        let w = window.as_weak();
        window.on_close_window(move || {
            if let Some(w) = w.upgrade() {
                let pos = w.window().position();
                let size = w.window().size();
                let state = backend::WindowState {
                    x: Some(pos.x),
                    y: Some(pos.y),
                    width: Some(size.width as f32),
                    height: Some(size.height as f32),
                    maximized: Some(w.window().is_maximized()),
                };
                backend::save_window_state(&state);
                w.hide().ok();
            }
        });
    }

    // Poll for AI health at startup (fast, background)
    {
        let window_weak = window.as_weak();
        let startup_timer = Rc::new(slint::Timer::default());
        let stop_handle = startup_timer.clone();
        let mut remaining = 30u32;
        startup_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(500),
            move || {
                backend::ensure_llama_running();
                let online = backend::check_llama_health();
                if let Some(w) = window_weak.upgrade() {
                    let was_online = w.get_ai_online();
                    w.set_ai_online(online);
                    if online && !was_online {
                        println!("llama.cpp connected");
                        w.set_status_text("Ready".into());
                        stop_handle.stop();
                        return;
                    }
                }
                remaining = remaining.saturating_sub(1);
                if remaining == 0 {
                    stop_handle.stop();
                }
            },
        );
    }

    window.run()
}

fn hex_color(s: &str) -> slint::Color {
    let s = s.trim_start_matches('#');
    let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
    slint::Color::from_rgb_u8(r, g, b)
}

fn apply_theme(window: &MainWindow, mode: &str) {
    let (bg_0, bg_50, bg_100, bg_200, bg_300, bg_400, bg_500,
         border_0, border_50, border_100, border_200,
         text_0, text_50, text_100, text_150, text_200, text_placeholder): (
        &str, &str, &str, &str, &str, &str, &str,
        &str, &str, &str, &str,
        &str, &str, &str, &str, &str, &str,
    ) = match mode {
        "light" => (
            "#e8e0d4", "#f0e8dc", "#faf4e8", "#f0e8da", "#e5dccd", "#d9cfbe", "#ccc2af",
            "#e5dccd", "#d9cfbe", "#ccc2af", "#bfb4a0",
            "#2c2418", "#4a3f30", "#7c6e5a", "#a69780", "#c4b8a6", "#d4c9b8",
        ),
        _ => (
            "#120e0b", "#1a1511", "#221c17", "#2c2520", "#383028", "#453b32", "#52473c",
            "#2c2520", "#383028", "#453b32", "#52473c",
            "#ede4d6", "#d4c9b8", "#a69780", "#7c6e5a", "#5c5444", "#4a3f30",
        ),
    };
    let theme = Theme::get(window);
    theme.set_bg_0(hex_color(bg_0));
    theme.set_bg_50(hex_color(bg_50));
    theme.set_bg_100(hex_color(bg_100));
    theme.set_bg_200(hex_color(bg_200));
    theme.set_bg_300(hex_color(bg_300));
    theme.set_bg_400(hex_color(bg_400));
    theme.set_bg_500(hex_color(bg_500));
    theme.set_border_0(hex_color(border_0));
    theme.set_border_50(hex_color(border_50));
    theme.set_border_100(hex_color(border_100));
    theme.set_border_200(hex_color(border_200));
    theme.set_text_0(hex_color(text_0));
    theme.set_text_50(hex_color(text_50));
    theme.set_text_100(hex_color(text_100));
    theme.set_text_150(hex_color(text_150));
    theme.set_text_200(hex_color(text_200));
    theme.set_text_placeholder(hex_color(text_placeholder));
    theme.set_text_link(if mode == "dark" {
        hex_color("#f59e0b")
    } else {
        hex_color("#b45309")
    });
    theme.set_accent_0(if mode == "dark" { hex_color("#f59e0b") } else { hex_color("#d97706") });
    theme.set_accent_50(if mode == "dark" { hex_color("#d97706") } else { hex_color("#b45309") });
    theme.set_accent_100(if mode == "dark" { hex_color("#b45309") } else { hex_color("#92400e") });
    let accent_bg = if mode == "dark" {
        hex_color("#2c2210")
    } else {
        hex_color("#fef3c7")
    };
    theme.set_accent_bg(accent_bg);
    theme.set_accent_text(if mode == "dark" { hex_color("#120e0b") } else { hex_color("#ffffff") });
    theme.set_success_0(if mode == "dark" { hex_color("#34d399") } else { hex_color("#059669") });
    theme.set_success_bg(if mode == "dark" { hex_color("#0c1a14") } else { hex_color("#ecfdf5") });
    theme.set_success_text(if mode == "dark" { hex_color("#6ee7b7") } else { hex_color("#065f46") });
    theme.set_warning_0(if mode == "dark" { hex_color("#fbbf24") } else { hex_color("#d97706") });
    theme.set_warning_bg(if mode == "dark" { hex_color("#1a1406") } else { hex_color("#fffbeb") });
    theme.set_warning_text(if mode == "dark" { hex_color("#fcd34d") } else { hex_color("#92400e") });
    theme.set_error_0(if mode == "dark" { hex_color("#fb7185") } else { hex_color("#e11d48") });
    theme.set_error_bg(if mode == "dark" { hex_color("#1c080e") } else { hex_color("#fff1f2") });
    theme.set_error_text(if mode == "dark" { hex_color("#fda4af") } else { hex_color("#9f1239") });
    theme.set_info_0(if mode == "dark" { hex_color("#38bdf8") } else { hex_color("#0284c7") });
    theme.set_info_bg(if mode == "dark" { hex_color("#081c28") } else { hex_color("#f0f9ff") });
    theme.set_info_text(if mode == "dark" { hex_color("#7dd3fc") } else { hex_color("#0369a1") });
    theme.set_surface_0(hex_color(bg_0));
    theme.set_surface_50(hex_color(bg_50));
    theme.set_surface_100(hex_color(bg_100));
    theme.set_divider(hex_color(border_0));
    theme.set_text_muted(hex_color(text_150));
    theme.set_is_dark(mode == "dark");
}

struct CurrentState {
    current_note: Option<String>,
    current_conversation: Option<String>,
    notes: Vec<NoteMeta>,
    conversations: Vec<ConversationMeta>,
}