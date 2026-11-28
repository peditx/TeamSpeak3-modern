# PeDitX-TS3

<div align="center">
  <img src="assets/logo.svg" alt="PeDitX-TS3 Logo" width="200" height="200">
  
  # PeDitX-TS3
  
  **A Modern TeamSpeak 3 Client for Windows & Linux**
  
  Built with Rust + GPUI • Native Performance • Modern UI
  
  [![GitHub Release](https://img.shields.io/github/v/release/peditx/TeamSpeak3-modern?style=for-the-badge)](https://github.com/peditx/TeamSpeak3-modern/releases)
  [![Build Status](https://img.shields.io/github/actions/workflow/status/peditx/TeamSpeak3-modern/build-release.yml?style=for-the-badge)](https://github.com/peditx/TeamSpeak3-modern/actions)
  [![License](https://img.shields.io/github/license/peditx/TeamSpeak3-modern?style=for-the-badge)](LICENSE)
  [![Rust](https://img.shields.io/badge/rust-1.80+-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
  [![GPUI](https://img.shields.io/badge/UI-GPUI-blue?style=for-the-badge)](https://github.com/zed-industries/zed)
</div>

---

## ✨ Features

| Feature | Description |
|---------|-------------|
| **🎙️ Voice Chat** | Opus codec (48kHz), VAD, Noise Suppression, Echo Cancellation, PTT |
| **🌳 Channel Tree** | Hierarchical server/channel view with user counts |
| **👥 User List** | Real-time speaking indicators, mute/deafen status, priority speaker |
| **💬 Chat** | Server, channel & private messaging with timestamps |
| **🎚️ Voice Studio** | Microphone volume, speaker volume, VAD sensitivity, Opus bitrate/complexity/FEC/DTX |
| **🔔 Smart Notifications** | Keyword alerts, sound packs, per-user priority, suppress while focused |
| **🎨 Theming** | 12 built-in themes (Tokyo Night, Catppuccin, Nord, Dracula, Gruvbox, Hackerman, Kanagawa, Rose Pine, Solarized, etc.) |
| **🔊 Sound Packs** | 5 built-in packs (TS3 Classic, Tactical Radio, Studio Chime, Esports Beep, Silent) |
| **💾 Persistence** | Server bookmarks, identities, settings auto-saved |
| **⌨️ Hotkeys** | PTT (Space), Mute (M), Deafen (D), Connect (Ctrl+N), Settings (Ctrl+,) |

---

## 📸 Screenshots

<div align="center">
  <table>
    <tr>
      <td align="center"><b>Main Window</b></td>
      <td align="center"><b>Voice Studio</b></td>
      <td align="center"><b>Settings - Appearance</b></td>
    </tr>
    <tr>
      <td><img src="assets/screenshots/main-window.png" width="300"></td>
      <td><img src="assets/screenshots/voice-studio.png" width="300"></td>
      <td><img src="assets/screenshots/settings-appearance.png" width="300"></td>
    </tr>
    <tr>
      <td align="center"><b>Settings - Notifications</b></td>
      <td align="center"><b>Server Rail</b></td>
      <td align="center"><b>Themes Preview</b></td>
    </tr>
    <tr>
      <td><img src="assets/screenshots/settings-notifications.png" width="300"></td>
      <td><img src="assets/screenshots/server-rail.png" width="300"></td>
      <td><img src="assets/screenshots/themes.png" width="300"></td>
    </tr>
  </table>
</div>

> **Note:** Screenshots will be added after first release. Run the app and press `F12` to capture!

---

## 🚀 Quick Start

### Download Pre-built Binaries

| Platform | Download |
|----------|----------|
| Windows x64 | [PeDitX-TS3-latest-windows-x64.exe](https://github.com/peditx/TeamSpeak3-modern/releases/latest) |
| Linux x64 | [PeDitX-TS3-latest-linux-x64](https://github.com/peditx/TeamSpeak3-modern/releases/latest) |

### Run from Source

```bash
# Prerequisites
# - Rust 1.80+
# - GPUI (private Zed registry - see below)

git clone https://github.com/peditx/TeamSpeak3-modern.git
cd TeamSpeak3-modern

# Build with TS3 protocol support
cargo build --release --workspace --features tsclient

# Run
./target/release/ts3-app
```

### GPUI Registry Access

This project uses **Zed's private GPUI framework**. You need access to their crate registry:

```toml
# ~/.cargo/config.toml
[registries]
zed = { index = "sparse+https://crates.zed.dev/" }

[registry.auth]
token = "your-zed-registry-token"  # Get from Zed team
```

Without GPUI access, the app builds with **MockClient** for UI development/testing.

---

## 🏗️ Architecture

```
TeamSpeak3-modern/
├── Cargo.toml                 # Workspace config
├── .github/workflows/         # CI/CD pipelines
├── assets/                    # Logo, fonts, screenshots
├── crates/
│   ├── ts3-core/              # Protocol layer (tsclient-rs + fallback)
│   ├── ts3-audio/             # Audio engine (Opus + cpal)
│   ├── ts3-ui/                # GPUI components
│   └── ts3-app/               # Main entry point
└── README.md
```

### Crate Breakdown

| Crate | Purpose |
|-------|---------|
| `ts3-core` | Protocol types, client trait, mock/real implementations |
| `ts3-audio` | Opus audio engine, VAD, PTT, sound packs |
| `ts3-ui` | GPUI components (channel tree, user list, chat, settings) |
| `ts3-app` | Main entry point, window, state management |

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Space` | Push-to-Talk (hold) |
| `M` | Toggle Mute |
| `D` | Toggle Deafen |
| `Ctrl+N` | Connect to Server |
| `Ctrl+Shift+D` | Disconnect |
| `Ctrl+ ,` | Open Settings |
| `Ctrl+]` | Next Server |
| `Ctrl+[` | Previous Server |

---

## 🎨 Built-in Themes

| Theme | Preview |
|-------|---------|
| Tokyo Night | ![Tokyo Night](https://img.shields.io/badge/-Tokyo%20Night-1a1b26?style=flat-square) |
| Catppuccin Mocha | ![Catppuccin](https://img.shields.io/badge/-Catppuccin-1e1e2e?style=flat-square) |
| Hackerman | ![Hackerman](https://img.shields.io/badge/-Hackerman-000000?style=flat-square) |
| Nord | ![Nord](https://img.shields.io/badge/-Nord-2e3440?style=flat-square) |
| Dracula | ![Dracula](https://img.shields.io/badge/-Dracula-282a36?style=flat-square) |
| Gruvbox Dark | ![Gruvbox](https://img.shields.io/badge/-Gruvbox-282828?style=flat-square) |
| Kanagawa | ![Kanagawa](https://img.shields.io/badge/-Kanagawa-1f1f28?style=flat-square) |
| Rose Pine | ![Rose Pine](https://img.shields.io/badge/-Rose%20Pine-191724?style=flat-square) |
| Solarized Dark | ![Solarized](https://img.shields.io/badge/-Solarized-002b36?style=flat-square) |
| Catppuccin Latte | ![Latte](https://img.shields.io/badge/-Latte-eff1f5?style=flat-square) |
| Gruvbox Light | ![Gruvbox Light](https://img.shields.io/badge/-Gruvbox%20Light-fbf1c7?style=flat-square) |
| Solarized Light | ![Solarized Light](https://img.shields.io/badge/-Solarized%20Light-fdf6e3?style=flat-square) |

---

## 🔊 Sound Packs

| Pack | Description |
|------|-------------|
| **TS3 Classic** | Original TeamSpeak 3 sounds |
| **Tactical Radio** | Military-style radio clicks/beeps |
| **Studio Chime** | Clean modern chimes |
| **Esports Beep** | Minimal beeps for competitive play |
| **Silent** | No sounds |

---

## 🛠️ Development

### Prerequisites

- Rust 1.80+
- GPUI registry access (Zed private registry)
- Windows 10/11 or Linux

### Build

```bash
# Clone
git clone https://github.com/peditx/TeamSpeak3-modern.git
cd TeamSpeak3-modern

# Build with TS3 protocol support
cargo build --release --workspace --features tsclient

# Run
./target/release/ts3-app
```

### GPUI Registry Access

```toml
# ~/.cargo/config.toml
[registries]
zed = { index = "sparse+https://crates.zed.dev/" }

[registry.auth]
token = "your-zed-registry-token"  # Get from Zed team
```

Without GPUI access, the app builds with **MockClient** for UI development/testing.

---

## 📦 CI/CD Pipeline

| Trigger | Action |
|---------|--------|
| Push tag `v*` | Build Windows + Linux → Create GitHub Release |
| Manual dispatch | Cross-compile Windows from Linux |
| Tag push | Build & push Docker image |

---

## 📄 License

MIT License - see [LICENSE](LICENSE) for details.

---

## 🙏 Acknowledgments

- **TeamSpeak Systems GmbH** - For the TS3 protocol
- **Zed Industries** - For the GPUI framework
- **dreamhax/tsclient-rs** - Modern TS3 client protocol library
- **PaulArgent/teamspeak-archive** - TS3 reference binaries

---

<div align="center">
  <sub>Built with ❤️ by <a href="https://github.com/peditx">peditx</a></sub>
  <br>
  <sub>Not affiliated with TeamSpeak Systems GmbH</sub>
</div>