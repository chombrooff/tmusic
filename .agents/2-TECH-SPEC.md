# Tech Spec: TMusic10

## 📄 BAGIAN 1: Tech Stack & Arsitektur

### Tech Stack
| Layer | Technology | Version |
|-------|------------|---------|
| Language | Rust | 2021 edition |
| UI Framework | ratatui + crossterm | 0.29 / 0.28 |
| Audio Engine | rodio | 0.19 |
| FFT Visualizer | rustfft | 6.0 |
| Metadata | id3 + metaflac | 1.4 / 0.2 |
| Serialization | serde + serde_json + toml | 1.x |
| D-Bus | zbus (blocking) | 4 |
| Encoding | base64 | 0.22 |
| YouTube | yt-dlp (eksternal) | latest |
| Video Player | mpv / VLC (eksternal) | latest |
| Build Tool | cargo | stable |
| Storage | File system (JSON cache + .m3u + .lrc) | — |
| Systems | libc | 0.2 |

### Arsitektur Sistem
```
Terminal (stdout)
    ↓
ratatui (TUI rendering) ←→ crossterm (input/event)
    ↓
App State (app.rs)
    ├── Player (player.rs) → rodio → ALSA/PulseAudio
    │     ├── Equalizer (equalizer.rs) — 10-band biquad
    │     ├── Crossfade — dual-sink fade (built-in player.rs)
    │     └── Cover Art (cover_art.rs) — ID3/FLAC + kitty inline
    ├── Visualizer (visualizer.rs) → rustfft → PCM stream
    ├── Lyrics (lyrics.rs) — LRC parser + sync engine
    ├── Queue (queue.rs) → Vec<Song>
    ├── Playlist (playlist.rs) → .m3u files
    ├── Browser (browser.rs) → ~/Music/
    ├── Library (library.rs) → JSON cache
    ├── YouTube (youtube.rs) → yt-dlp (subprocess)
    ├── MPRIS (mpris.rs) → zbus → D-Bus
    ├── Config (config.rs) → config.toml + keybinding parse
    └── Theme (theme.rs) → 5 color themes
```

### Struktur Folder (Saat Ini)
```
src/
├── main.rs              # Event loop, terminal setup, CLI args
├── app.rs               # App state, actions, page management
├── browser.rs           # Music folder browser
├── config.rs            # config.toml load/save, keybinding parse
├── cover_art.rs         # ID3/FLAC picture extraction + kitty inline render
├── equalizer.rs         # 10-band biquad biquad filter EQ
├── library.rs           # Library scanner + JSON cache
├── lyrics.rs            # LRC parser + sync display engine
├── mpris.rs             # D-Bus MPRIS2 server via zbus
├── player.rs            # Audio engine (rodio) + crossfade + ID3 + EQ integration
├── playlist.rs          # .m3u save/load
├── queue.rs             # Queue + shuffle + repeat
├── theme.rs             # 5 color themes
├── ui.rs                # TUI rendering (ratatui) — EQ page, lyrics, help
├── ui_visualizer.rs     # Visualizer widget rendering
├── visualizer.rs        # FFT spectrum (rustfft)
└── youtube.rs           # YouTube search, download, video
```

### Modularitas — Target Restruktur (V2)
Setiap modul harus memiliki folder sendiri dengan sub-modul:

```
src/
├── main.rs
├── app.rs → app/              # App state, actions, page management
├── config.rs → config/        # config.toml, keybinding parse
├── player.rs → player/        # Audio engine, sink, decoder
├── ui.rs → ui/                # Layout, widgets, components
├── browser.rs → browser/      # Folder browser
├── library.rs → library/      # Library scanner, cache
├── queue.rs → queue/          # Queue logic, shuffle, repeat
├── playlist.rs → playlist/    # .m3u persistence
├── theme.rs → theme/          # Color themes
├── visualizer.rs → visualizer/ # FFT analysis + render
├── youtube.rs → youtube/      # YouTube integration
├── cover_art.rs → cover_art/  # Cover extraction + render
├── equalizer.rs → equalizer/  # EQ filter + UI
├── lyrics.rs → lyrics/        # LRC parser + display
├── mpris.rs → mpris/          # D-Bus MPRIS2 server
├── ui_visualizer.rs →         # Merged ke visualizer/

Contoh struktur per modul (player/):
  player/
  ├── mod.rs          # Re-export public API
  ├── model.rs        # PlayerState, PlaybackStatus, dll.
  ├── service.rs      # Play, pause, stop, seek, volume
  ├── controller.rs   # Handler untuk event dari app.rs
  └── crossfade.rs    # Dual-sink fade logic
```

### Justifikasi
- **Rust:** Performance + safety + zero-cost abstractions, cocok untuk audio real-time & D-Bus
- **ratatui:** TUI framework paling mature di ekosistem Rust, widget-based, komunitas besar
- **rodio:** Multi-format decoding via satu API, Sink + Source trait sederhana
- **zbus:** Pure Rust D-Bus implementation, async + blocking API, MPRIS2 compliance
- **File-based:** Desktop app offline, tidak perlu database server, portable
- **Modularitas:** Setiap fitur dipisah ke file/modul sendiri sesuai Single Responsibility Principle

---

## 📄 BAGIAN 2: Database Design

### Ringkasan Database
| Item | Detail |
|------|--------|
| Database | Tidak ada (file-based) |
| Storage Format | JSON cache + .m3u playlist + .lrc lyrics + config.toml |
| Pendekatan | File system dengan serialisasi (serde) |
| Tools Migrasi | Tidak diperlukan |

### Entity Overview

| Entity | Key Fields | Relasi |
|--------|-----------|--------|
| **Song (metadata)** | path, title, artist, album, duration, format, has_cover, has_lyrics | → Queue (Vec in-memory) |
| **Queue** | Vec\<Song\>, current_index, shuffle_mode, repeat_mode | → Playlist (.m3u) |
| **Playlist (.m3u)** | file path, list of song paths (absolute/relative) | File-based |
| **Library Cache** | JSON: scanned_at, daftar Song | `~/.cache/tmusic10/library.json` |
| **Config (toml)** | theme, default_volume, keys, crossfade, eq | `~/.config/tmusic10/config.toml` |
| **Lyrics (.lrc)** | [mm:ss.xx] line content, offset, metadata tags | Sidecar file (song.lrc) |

### Cache & Config File Structure

**Library Cache** (`~/.cache/tmusic10/library.json`):
```json
{
  "scanned_at": "2026-07-12T10:00:00Z",
  "songs": [
    {
      "path": "/home/user/Music/album/song.mp3",
      "title": "Song Title",
      "artist": "Artist",
      "album": "Album",
      "duration_secs": 245,
      "format": "MP3"
    }
  ]
}
```

**Config** (`~/.config/tmusic10/config.toml`):
```toml
theme = "nord"
default_volume = 70
visualizer = "bars"
sensitivity = 4.0

[crossfade]
enabled = true
duration_secs = 3.0

[keybindings]
play_pause = "Space"
stop = "s"
next = "n"
previous = "p"
seek_forward = "Right"
seek_backward = "Left"
volume_up = "+"
volume_down = "-"
visualizer_mode = "v"
theme_cycle = "t"
# ... 25 binding fields total
```

**Playlist** (`~/Music/playlists/*.m3u`):
Standard extended .m3u — path per baris.

### Index Strategy
- Pencarian file via filesystem walk + in-memory Vec filtering
- Hashmap lookup untuk queue by index (O(1))
- Linear scan untuk LRC timestamp lookup (O(n), n ≤ 200 typical)

---

## 📄 BAGIAN 3: Interface Design

### Interface: TUI (Terminal User Interface)
5 halaman (tab) + 1 panel overlay:

| Page | Key | Konten |
|------|-----|--------|
| **Playlist** | `Tab` / `1` | Queue list, current track highlight, Now Playing panel |
| **Browser** | `Tab` / `2` | Tree folder browser ~/Music/ |
| **YouTube** | `Tab` / `3` | Search input, result list, download/video actions |
| **Help** | `Tab` / `4` | Keyboard shortcut reference |
| **Equalizer** | `E` | 10-band gain sliders (overlay page) |

### Internal Module API (Rust traits/structs)

#### Audio Engine (`player.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `new()` | `() -> Player` | Init rodio OutputStream + Sink |
| `play(path)` | `(&Path) -> Result<()>` | Load & decode file, start playback |
| `pause()` | | Toggle pause/resume |
| `stop()` | | Stop & clear sink |
| `seek(secs)` | `(f64)` | Jump to position |
| `volume(level)` | `(f32)` | Set volume 0.0–1.0 |
| `get_elapsed()` | `() -> f64` | Current playback position |
| `get_duration()` | `() -> f64` | Total track duration |
| `is_playing()` | `() -> bool` | Playback status |
| `get_audio_samples()` | `() -> Vec<f32>` | PCM samples for EQ + FFT |
| `tick_crossfade()` | `(f64, f64)` | Crossfade progression |
| `finish_crossfade()` | `(f64)` | Complete crossfade transition |

#### Equalizer (`equalizer.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `new()` | `() -> Equalizer` | Init 10 bands at 0dB |
| `set_gain(band, gain)` | `(usize, f32)` | Set band gain (-12..+12 dB) |
| `get_gain(band)` | `(usize) -> f32` | Get band gain |
| `reset()` | | Reset all gains to 0dB |
| `set_enabled(on)` | `(bool)` | Bypass/engage EQ |
| `process_samples(input)` | `(&[f32]) -> Vec<f32>` | Apply biquad cascade |

#### Lyrics (`lyrics.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `parse(content)` | `(&str) -> Lyrics` | Parse LRC text into timed lines |
| `load_from_file(path)` | `(&Path) -> Option<Lyrics>` | Load .lrc sidecar file |
| `current_line(elapsed)` | `(f64) -> Option<&str>` | Get active lyric line |

#### MPRIS (`mpris.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `start(state, cmd_queue)` | `(MprisState, Arc<Mutex<...>>)` | Spawn D-Bus server thread |
| MPRIS Properties | `Identity`, `DesktopEntry`, `CanPlay`, dll. | Root interface |
| MPRIS Methods | `Play`, `Pause`, `PlayPause`, `Next`, `Previous`, `Stop`, `Seek`, `SetPosition`, `OpenUri` | Player interface |

#### Config (`config.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `load()` | `() -> Result<Config>` | Parse ~/.config/tmusic10/config.toml |
| `crossfade()` | `() -> CrossfadeConfig` | Crossfade settings |
| `keybindings()` | `() -> KeybindingsConfig` | Key mapping |
| `parse_keybinding(s)` | `(&str) -> Option<KeyEvent>` | String → crossterm KeyEvent |
| `parse_keycode(s)` | `(&str) -> Option<KeyCode>` | String → crossterm KeyCode |

#### Cover Art (`cover_art.rs`)
| Method | Signature | Description |
|--------|-----------|-------------|
| `extract(path)` | `(&Path) -> Option<Vec<u8>>` | Extract cover from ID3/FLAC |
| `render_inline_cover(data)` | `(&[u8], (u16, u16)) -> Vec<u8>` | Kitty protocol escape seq |

### Event → Action Mapping (Keyboard)

| Key | Action | Module |
|-----|--------|--------|
| `Space` | Play/Pause | player |
| `S` | Stop | player |
| `N` / `>` | Next | queue → player |
| `P` / `<` | Previous | queue → player |
| `←` / `→` | Seek ±5s | player |
| `+` / `-` | Volume ±5% | player |
| `A` | Add to queue | browser → queue |
| `D` / `Del` | Remove from queue / Download YT | queue / youtube |
| `C` | Clear queue | queue |
| `Y` | Save playlist | queue → playlist |
| `L` | Load playlist | playlist → queue |
| `V` | Cycle visualizer / Play YT video | visualizer / youtube |
| `T` | Cycle theme | theme |
| `Tab` / `1-4` | Switch page | app |
| `Ctrl+R` | Refresh library | library |
| `E` | Toggle Equalizer page | app |
| `Escape` / `E` | Close EQ page | app |
| `Mouse click` | Seek / Select | player / ui |
| `Mouse scroll` | Volume / Navigasi | player / browser |

### EQ Page Controls
| Key | Action |
|-----|--------|
| `↑` / `↓` | Select band |
| `←` / `→` | Adjust gain ±1dB |
| `Space` | Toggle EQ on/off |
| `R` | Reset all bands to 0dB |

---

## 📄 BAGIAN 4: Alur Logika & Business Rules

### Alur Pemutaran Lokal
1. User navigasi di browser → pilih file/folder → Enter
2. `app.rs` kirim path ke `queue.rs` → set sebagai current
3. `queue.rs` kirim sinyal ke `player.rs` → rodio load & decode file
4. `player.rs` stream audio ke sound device (ALSA/PulseAudio via rodio)
5. `player::get_audio_samples()` ambil PCM → `equalizer::process_samples()` terapkan filter → FFT
6. Jika file `.lrc` sidecar ditemukan → `lyrics::load_from_file()` → sync display di Now Playing
7. Jika cover art ditemukan → `cover_art::render_inline_cover()` → tampilkan via kitty protocol
8. `visualizer.rs` ambil PCM samples → rustfft proses FFT → render di UI
9. `ui.rs` update Now Playing Panel (ID3 metadata, progress bar, elapsed/total)
10. `mpris.rs` sync state ke D-Bus (title, artist, status, position)
11. Saat lagu selesai → jika crossfade aktif → `tick_crossfade()` + `finish_crossfade()` → auto next

### Alur Crossfade
1. Lagu saat ini mendekati akhir (≤3s remaining)
2. `player.rs` mulai decode lagu berikutnya di sink kedua
3. Volume sink saat ini turun (fade-out), volume sink baru naik (fade-in)
4. Setelah fade selesai → sink lama di-stop, sink baru jadi primary
5. Crossfade duration konfigurabel di `config.toml` `[crossfade].duration_secs`

### Alur Equalizer
1. User tekan `E` → `Page::Eq` diaktifkan di `app.rs`
2. UI render `ui::render_eq_page()` — 10 band slider + enable toggle
3. User navigasi band dengan `↑`/`↓`, adjust gain dengan `←`/`→`
4. Setiap perubahan → `Equalizer::set_gain(band, gain)` update coefficients
5. `player::get_audio_samples()` panggil `Equalizer::process_samples()` sebelum FFT
6. Tekan `E`/`Escape` → kembali ke halaman sebelumnya

### Alur YouTube
1. User buka YouTube page (Tab/3) → pilih "Search YouTube"
2. Input query → `app.rs` panggil `youtube.rs` → spawn yt-dlp subprocess
3. yt-dlp return JSON → `youtube.rs` parse → tampilkan hasil di UI
4. User pilih hasil:
   - **Enter (play audio):** yt-dlp stream URL → rodio playback via /tmp/
   - **D (download):** yt-dlp download ke `~/Music/YouTube/`
   - **V (video):** spawn mpv dengan URL

### Alur MPRIS
1. `main.rs` panggil `mpris::start(state, cmd_queue)` di thread terpisah
2. zbus register `org.mpris.MediaPlayer2` + `.Player` interfaces
3. D-Bus client (playerctl) kirim method call → masuk ke `cmd_queue`
4. `app.rs` periodically check `cmd_queue` → proses perintah (Play/Pause/Next/Seek)
5. State update dari `player.rs` → sync ke `MprisState` → zbus Properties

### Alur Lyrics
1. Saat lagu diputar → `lyrics.rs` cari file `.lrc` sidecar (song.mp3.lrc)
2. Jika ditemukan → `Lyrics::parse()` → timed lines + metadata
3. `app::update_lyrics()` panggil `current_line(elapsed)` setiap tick
4. `ui.rs` render line aktif di Now Playing panel (highlighted)

### Business Rules
- Volume range **0–100%**, default 70%
- Seek hanya aktif saat **playing**
- Crossfade default **3 detik**, hanya aktif jika enabled di config
- EQ range **-12dB sampai +12dB** per band (32Hz, 64Hz, 125Hz, 250Hz, 500Hz, 1kHz, 2kHz, 4kHz, 8kHz, 16kHz)
- LRC file naming: `{song}.lrc` (sidecar), multi-timestamp didukung
- File non-audio di-skip saat scan library
- yt-dlp **timeout 30 detik** untuk setiap request
- Library cache JSON di-refresh hanya jika Ctrl+R atau scan ulang
- YouTube download path: `~/Music/YouTube/{title}.{ext}`
- Visualizer nonaktif saat tidak ada lagu diputar
- Theme persist di session saja (default reset ke tema config)
- MPRIS hanya aktif di Linux (feature-gated)
- Kitty protocol untuk inline cover art, fallback ke text "♪" jika terminal tidak support

---

## 📄 BAGIAN 5: Keamanan, Performa, Modularitas & Deployment

### Keamanan
- **No network listener** — pure TUI, tidak ada port terbuka (kecuali D-Bus via zbus)
- **Sanitasi input** — URL/query ke yt-dlp di-escape untuk cegah shell injection
- **File path sanitasi** — cegah path traversal di file browser
- **No telemetry** — zero data collection
- **Temporary file cleanup** — /tmp/ youtube cache auto-hapus
- **D-Bus scope** — MPRIS hanya terima koneksi dari session bus (tidak sistem)

### Performa
- **Event loop non-blocking** — input handling tidak nge-block audio (50ms poll)
- **FFT di thread terpisah** — visualizer tidak ganggu rendering UI
- **Library cache JSON** — scan ulang hanya saat Ctrl+R atau first run
- **Lazy loading** — file audio hanya di-decode saat akan diputar
- **Rendering rate** — UI update ratatui sinkron dengan crossterm poll
- **EQ processing** — biquad cascade O(n) per sample, sangat ringan
- **Crossfade** — dual-sink, fade O(1) per tick

### Modularitas (PRD Bagian 7)
- **Batasan file:** Maksimal 300–500 baris per file. File yang sudah melampaui (>500) akan di-refactor secara bertahap.
- **Pemecahan bertahap:** Setiap modul refactor dipecah menjadi:
  - `model.rs` — Struktur data, enum, konstanta
  - `service.rs` — Logika bisnis
  - `controller.rs` — Handler / event binding
  - `ui.rs` atau `component.rs` — Widget rendering (jika perlu render di UI)
  - `repository.rs` — I/O file (jika perlu akses file system)
  - `utility.rs` — Fungsi bantu
- **Prioritas refactor (file > 500 baris):**
  1. `app.rs` (1,062 LOC) → `app/` folder dengan sub-modul
  2. `ui.rs` (1,151 LOC) → `ui/` folder dengan widget per-file
  3. `player.rs` (607 LOC) → `player/` folder
- **Single Responsibility:** Satu file = satu tanggung jawab. Tidak boleh menggabungkan fitur tidak berkaitan.
- **Fungsi maksimal 50 baris.** Fungsi yang lebih panjang harus dipecah.

### Deployment
| Metode | Command |
|--------|---------|
| Build & install | `cargo build --release && ./install.sh` |
| Run langsung | `cargo run --release` |
| Uninstall | `./uninstall.sh` atau `cargo uninstall tmusic10` |

### Future Distribution
- AUR (Arch Linux) — `.PKGBUILD`
- .deb (Debian/Ubuntu) — via cargo-deb
- AppImage — via cargo-appimage
- Homebrew (Linuxbrew) — formula

### Development Setup
```bash
# System dependencies
sudo apt install libasound2-dev libdbus-1-dev pkg-config yt-dlp ffmpeg mpv

# Run
cargo run --release

# Run tests
cargo test

# Lint
cargo clippy
```

### Unit Test Coverage
| Module | Tests | Scope |
|--------|-------|-------|
| `equalizer.rs` | 5 | Band gain, process, reset, enable toggle |
| `lyrics.rs` | 6 | LRC parse, multi-timestamp, offset, current_line |
| `config.rs` | 6 | Load, keybinding parse, crossfade config |
| Other modules | 46 | Queue, playlist, theme, player, visualizer |
| **Total** | **63** | **All passing** |
