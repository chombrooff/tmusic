# ♪ TMusic10 With MPV

> Terminal music player with ncmpcpp-style interface — play local audio, search YouTube, & watch videos directly from your terminal.

![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust)
![License](https://img.shields.io/badge/License-MIT-blue)
![Platform](https://img.shields.io/badge/Platform-Linux-brightgreen)
![TUI](https://img.shields.io/badge/TUI-ratatui-purple)

---

## ✨ Features

### 🎵 Music Player
- Local audio playback: **MP3, FLAC, WAV, OGG, M4A** from `~/Music`
- Progress bar with **click-to-seek** (mouse support)
- Volume control (keyboard `+`/`-` + **mouse scroll**)
- Shuffle and repeat modes (Off / All / One)

### 🔍 YouTube Integration (Audio + Video)
| Action | Key |
|--------|:---:|
| **Search YouTube** from within the app | Enter |
| **Play audio** (download to `/tmp/`, auto-play) | Enter |
| **Save audio** permanently to `~/Music/YouTube/` | D |
| **Watch video** in **mpv** / **VLC** | V |

> No browser needed. Search, play, and watch YouTube entirely from your terminal.

### 🌈 Audio Visualizer (7 Modes)
```
 Bars  │  Radial  │  Wave  │  Mirror Bars  │  Pulse  │  Dynamic Frequency  │  Off
```
- Real-time **FFT** spectrum analysis (rustfft)
- **Logarithmic** frequency bin mapping (20 Hz – 20 kHz)
- Smooth animations with **peak hold** and **decay**
- Toggle with `V` key (or cycle through all modes)

### 📋 Playlist Management
- Dynamic queue with add / remove / reorder
- Save playlists as `.m3u` files
- Load saved playlists
- **Track count** & **total duration** display
- Auto-scan music library from `~/Music`
- Music library browser with **expandable folder tree**

### 🎨 Themes
5 built-in color themes — cycle with `T` key:
```
 Default  │  Nord  │  Dracula  │  Catppuccin  │  Tokyo Night
```

### 📊 Now Playing Panel
- Song title, artist, album (from ID3 tags)
- Elapsed / total time, queue position
- Active visualizer mode, shuffle / repeat status

---

## 📸 Screenshots

```
Coming soon…
```

---

## 🧰 System Requirements

```bash
# Required: Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Audio library
## Arch Linux
sudo pacman -S alsa-lib pkgconf
## Ubuntu / Debian
sudo apt install libasound2-dev pkg-config

# YouTube (optional — needed for search & download)
sudo apt install yt-dlp ffmpeg

# Video playback (optional — needed for `V` key video feature)
sudo apt install mpv
```

---

## 📦 Installation

### Automatic (recommended)

```bash
git clone https://github.com/YOUR_USERNAME/tmusic10.git
cd tmusic10
chmod +x install.sh
./install.sh
```

The script installs Rust, ALSA libraries, yt-dlp, ffmpeg, and mpv (if needed), then builds and installs `tmusic10`.

### Manual

```bash
# Build & install
cd tmusic10
cargo install --path .

# Dependencies (optional)
sudo apt install yt-dlp ffmpeg mpv
```

After installation, run `tmusic10` from anywhere.

### Run Directly (no install)

```bash
cd tmusic10
cargo run --release
```

### Uninstall

```bash
./uninstall.sh
# or
cargo uninstall tmusic10
```

> `~/Music` and downloaded files will **not** be deleted.

---

## ⌨️ Keyboard Controls

| Category | Key | Action |
|----------|:---:|--------|
| **Navigation** | `↑/↓` / `k/j` | Move up / down |
| | `Enter` | Open folder / Play / Confirm |
| | `Backspace` / `Esc` | Collapse / Cancel |
| | `Tab` | Cycle pages (Playlist → Browser → YouTube → Help) |
| | `1` `2` `3` `4` | Go to Playlist / Browser / YouTube / Help |
| **Playback** | `Space` | Play / Pause |
| | `S` | Stop |
| | `N` / `>` | Next track |
| | `P` / `<` | Previous track |
| | `←` / `→` | Seek backward / forward 5s |
| | `+` / `=` | Volume up (+5%) |
| | `-` | Volume down (-5%) |
| **Visualizer** | `V` | Cycle visualizer mode *(or play YouTube video on YouTube page)* |
| | `T` | Cycle color theme |
| **Queue** | `A` (Browser) | Add file / folder to queue |
| | `D` / `Del` | Remove from queue / Download YouTube audio |
| | `C` | Clear queue |
| **Playlist** | `Y` | Save queue as playlist |
| | `L` | Load playlist |
| **YouTube** | `Enter` (results) | Play audio |
| | `D` (results) | Save audio to `~/Music/YouTube/` |
| | `V` (results) | Play video in mpv / VLC |
| **Library** | `Ctrl+R` | Refresh music library |

---

## 🎬 YouTube Usage

1. Press `3` to open **YouTube** page
2. Choose **Search YouTube** → type query → Enter
3. Browse results:
   - **Enter** → play audio (downloads to `/tmp/tmusic10-youtube/`)
   - **D** → save audio permanently to `~/Music/YouTube/`
   - **V** → open video in **mpv** (or VLC)
4. Or choose **Enter URL** → paste YouTube link → Enter to play audio

> ⚠ Video playback requires `mpv` or `vlc`. Install: `sudo apt install mpv`

---

## 🏗 Project Structure

```
tmusic10/
├── Cargo.toml          # Dependencies & build config
├── README.md           # This file
├── install.sh          # Automatic install script
├── uninstall.sh        # Uninstall script
└── src/
    ├── main.rs         # Event loop, terminal, CLI args
    ├── app/            # App state machine (model, service, navigation, handlers)
    ├── browser/        # Music folder browser (~/Music)
    ├── config/         # Config load/save & keybinding parser
    ├── cover_art/      # ID3/FLAC cover extraction
    ├── equalizer.rs    # 10-band biquad filter EQ
    ├── library/        # Music library scanner + JSON cache
    ├── lyrics.rs       # LRC parser + sync engine
    ├── mpris.rs        # D-Bus MPRIS2 server
    ├── player/         # Audio engine (model, decoder, service, crossfade)
    ├── playlist/       # .m3u save/load
    ├── queue/          # Queue with shuffle & repeat
    ├── theme/          # 5 color themes
    ├── ui/             # TUI rendering (pages, components, visualizer)
    ├── visualizer/     # FFT spectrum visualizer (7 modes)
    └── youtube/        # YouTube search + download + video playback
```

---

## 🔧 Troubleshooting

```bash
# Audio error — missing ALSA library
sudo apt install libasound2-dev pkg-config

# yt-dlp not found
sudo apt install yt-dlp
# or via pip
pip3 install yt-dlp

# ffmpeg required
sudo apt install ffmpeg

# No video player found
sudo apt install mpv

# Terminal corrupted after crash
reset

# Visualizer not animating
export COLORTERM=truecolor
tmusic10

# Check dependencies
which yt-dlp && yt-dlp --version
which ffmpeg && ffmpeg -version
which mpv && mpv --version
```

---

## 🛠 Tech Stack

| Component | Library |
|-----------|---------|
| **Terminal UI** | [ratatui](https://crates.io/crates/ratatui) + [crossterm](https://crates.io/crates/crossterm) |
| **Audio Playback** | [rodio](https://crates.io/crates/rodio) (MP3/FLAC/WAV/OGG) |
| **FFT Visualizer** | [rustfft](https://crates.io/crates/rustfft) |
| **YouTube** | [yt-dlp](https://github.com/yt-dlp/yt-dlp) (external) |
| **Video Player** | [mpv](https://mpv.io/) / [VLC](https://www.videolan.org/) (external) |
| **Metadata** | [id3](https://crates.io/crates/id3) |
| **Serialization** | [serde_json](https://crates.io/crates/serde_json) |
| **Error Handling** | [anyhow](https://crates.io/crates/anyhow) |

---

## 📄 License

MIT — feel free to use, modify, and share.

---

<p align="center">
  Made with ♥ and Rust
</p>
# tmusic
