# Timbo

A private, offline AI-powered note-taking app. A lightweight offline AI workspace desktop app built in Rust with local LLM support.

## Quick Start

```sh
cargo run --release
```

The app starts the AI backend (llama.cpp) automatically in the background — no separate steps needed.

## Desktop Shortcut

After building the release binary, install the launcher so you can double-click to open Timbo from your app menu or desktop:

```sh
# 1. Build the release binary
cargo build --release

# 2. Make the .desktop file executable
chmod +x timbo.desktop

# 3. Install it to the app menu
cp timbo.desktop ~/.local/share/applications/

# 4. (Optional) Place it on the desktop
cp timbo.desktop ~/Desktop/timbo.desktop
```

The icon referenced in `timbo.desktop` uses an absolute path (`/home/abdi/timbo/assets/icons/timbo.png`). If you move the project folder, update the `Icon=` and `Exec=` lines in `timbo.desktop` to match the new location.

### What happens on launch

- The desktop shortcut calls the release binary at `target/release/timbo`
- The binary starts the llama.cpp AI server in the background
- The UI window opens immediately (AI connects in the background)
- No terminal window is shown (`Terminal=false`)
