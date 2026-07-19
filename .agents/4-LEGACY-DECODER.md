# Legacy Decoder: TMusic10

## Ringkasan

| Item | Detail |
|------|--------|
| Bahasa | Rust (edition 2021) |
| Total LOC | ~7.000+ (15 folders, 4 flat files) |
| Dependensi | 17 crate |
| Tipe | Terminal Music Player (TUI) |
| Platform | Linux (ALSA/PulseAudio via rodio, yt-dlp eksternal, D-Bus via zbus) |
| Status Build | ✅ Clean compile (0 error) |
| Clippy | ✅ 0 style errors (4 dead-code warnings intentional) |
| Unit Tests | ✅ **63 tests**, all passing |
| Git | ✅ Initialized (1 commit) |

---

## Tech Stack

| Layer | Teknologi |
|-------|-----------|
| TUI Framework | `ratatui 0.29` (widget-based rendering) |
| Terminal I/O | `crossterm 0.28` (raw mode, event, mouse) |
| Audio Playback | `rodio 0.19` (MP3/FLAC/WAV/Vorbis, Sink + Source trait) |
| Audio Analysis | `rustfft 6` (FFT, Complex<T>, Hann window) |
| Metadata MP3 | `id3 1.4` (Tag::read_from_path, artist/album/genre/track) |
| Metadata FLAC | `metaflac 0.2` (Vorbis comments) |
| Config | `toml 0.8` + `serde 1` (~/.config/tmusic10/config.toml) |
| YouTube | `yt-dlp` subprocess via `std::process::Command` |
| Serialization | `serde 1` + `serde_json 1` (search JSON, library cache) |
| Error Handling | `anyhow 1.0` (Context, bail, Result) |
| Systems | `libc 0.2` (dup2 stderr redirect) |

---

## Arsitektur

### Dependency Graph
```
main.rs (entry point, event loop, keybindings)
  ├── config/ (config.toml model + parser)
  ├── cover_art/ (ID3/FLAC picture extraction + inline kitty render)
  ├── equalizer.rs (10-band biquad filter EQ)
  ├── lyrics.rs (LRC parser + sync engine)
  ├── mpris.rs (D-Bus MPRIS2 server via zbus)
  ├── app/ (state machine: model, service, navigation, handlers)
  │     ├── player/ → rodio (model, decoder, service, crossfade)
  │     │     ├── cover_art::extract_cover (on track start)
  │     │     ├── equalizer::Equalizer (sample processing)
  │     │     └── crossfade (dual-sink fade)
  │     ├── queue/ (Vec-based queue + LCG shuffle)
  │     ├── browser/ (tree folder browser)
  │     ├── library/ (JSON cache + scanner)
  │     ├── playlist/ (.m3u persistence)
  │     ├── visualizer/ → rustfft (FFT + 7 modes)
  │     ├── youtube/ → yt-dlp (subprocess trait)
  │     ├── theme/ (5 color themes)
  │     └── lyrics (sync display)
  ├── ui/ (ratatui: pages, components, tabs)
  └── visualizer/ (FFT engine + 7-mode rendering)
```

### Alur Event Loop
```
crossterm poll(50ms)
  → Event::Key → app.handle_key() → action → ui::draw()
  → Event::Mouse → app.handle_mouse() → seek/volume → ui::draw()
  → tick() → player.tick() + visualizer.update() + library.poll()
            + update_notification() + auto_next()
```

### Startup Flow
```
main()
  → Config::load()  (baca ~/.config/tmusic10/config.toml — theme, keybind, crossfade, eq)
  → parse_args()    (overwrite config via CLI --visualizer)
  → Visualizer::new(vis_mode).with_sensitivity(cfg.sensitivity)
  → Player::new()
     → player.set_volume(cfg.default_volume)
     → player.set_crossfade(cfg.crossfade.enabled, cfg.crossfade.duration_secs)
  → Theme::from_config(&cfg.theme)
  → MprisServer::new(Arc<Mutex<MprisActionHandler>>)  (D-Bus thread)
  → App::new(visualizer, volume, &config)
  → run_app()
```

### Struktur File

| Folder/File | Lines | Fungsi |
|-------------|-------|--------|
| `ui/` | ~1.100 | TUI rendering (mod.rs dispatcher + 9 page/component files) |
| `app/` | ~1.020 | State machine (model, service, navigation, eq/mpris/lyrics/youtube handlers) |
| `player/` | ~670 | Audio engine (model, decoder, service, crossfade) |
| `visualizer/` | ~610 | FFT + 7 modes + rendering (model, fft, render) |
| `queue/` | ~450 | Queue management + 18 unit tests |
| `library/` | ~410 | Library scanner + JSON cache + auto-poll |
| `config/` | ~410 | Config model + parser + keybinding |
| `main.rs` | ~297 | Entry point, CLI args, keybinding routing |
| `youtube/` | ~280 | YouTube integration (model + service trait-based) |
| `playlist/` | ~260 | .m3u save/load + 8 unit tests |
| `lyrics.rs` | ~250 | LRC parser + sync engine + 6 unit tests |
| `browser/` | ~230 | Folder tree navigation (model + service) |
| `theme/` | ~170 | 5 color themes + `from_config()` |
| `equalizer.rs` | ~174 | 10-band biquad EQ + 5 unit tests |
| `mpris.rs` | ~174 | D-Bus MPRIS2 server via zbus |
| `cover_art/` | ~125 | Cover art extraction + kitty inline + 3 unit tests |

---

## Business Logic & Rules

### Queue (queue/)
- **Add**: Auto-insert di play_order — shuffle → random pos, non-shuffle → append
- **Remove**: `remove_at()` hapus dari entries + play_order, adjust index > removed
- **Clear**: Reset entries, play_order, play_pos, selected_index
- **Navigation**: move_up/move_down clamp di selected_index; next/prev berdasarkan play_order
- **Shuffle**: LCG permutation (PCG-style), seed dari hash path track pertama
- **Repeat**:
  - `Off` — stop saat queue habis (next return false)
  - `All` — wrap around modulo
  - `One` — loop current track (tidak advance play_pos)

### Player (player/)
- **Playback**: rodio Sink, SampleSource wrapper tangkap PCM untuk visualizer
- **Pause**: sink.pause() + tracking elapsed via Instant
- **Seek**: forward/backward (detik), ratio (0-1), absolute Duration — via sink.try_seek()
- **Volume**: Range 0.0–2.0 (0-200%), default dari config, increment 0.05
- **Metadata**:
  - MP3 → `id3::Tag`
  - FLAC → `metaflac::Tag` (Vorbis comments)
  - OGG/WAV/M4A → `id3::Tag` (best-effort)
- **Cover Art**: `cover_art::extract_cover()` otomatis saat play — APIC + FLAC picture
- **Audio Capture**: Ring buffer via `Arc<Mutex<VecDeque<f32>>>`, max 8192 samples

### Config (config/)
- **Path**: `~/.config/tmusic10/config.toml`
- **Fields**: theme, default_volume, visualizer, sensitivity, notifications.enabled
- **Auto-save**: Default config dibuat otomatis jika file tidak ada
- **Override**: CLI `--visualizer` override config

### Notifications (app/)
- **Trigger**: `update_notification()` dipanggil tiap tick
- **Tool**: `notify-send` (desktop notification)
- **Content**: `Artist — Title` atau `Title` saja jika tidak ada artist
- **Filter**: Hanya trigger jika track berubah (cek `notif_last_title`)

### Cover Art (cover_art/)
- **Extraction**: ID3 APIC frame (MP3/OGG/WAV/M4A) + metaflac Picture (FLAC)
- **Cache**: `~/.cache/tmusic10/cover.{jpg,png}`
- **Viewer**: `Alt+C` → `xdg-open` external viewer
- **Indicator**: `Available (Alt+C to open)` di Now Playing panel

### Browser (browser/)
- **Root**: `~/Music/` (HOME env)
- **Navigation**: Expand/collapse folder tree, sorted alphabetical
- **Filter**: Hanya `mp3`, `flac`, `wav`, `ogg`, `m4a` — hidden files (.dotfiles) di-skip
- **Add**: `all_files_in_selected_folder()` → recursive collect semua audio dalam folder

### Library (library/)
- **Cache**: JSON di `~/.cache/tmusic10/library.json`
- **Scanner**: Recursive scan `~/Music/`, skip dotfiles
- **Auto-poll**: Tiap 5 detik cek perubahan file (add/remove/modify via mtime)
- **Metadata**: Sama seperti player + genre, track_number, year

### Playlist (playlist/)
- **Format**: `.m3u` — satu baris per track: `nama|path`
- **Path**: `~/Music/playlists/`
- **Load**: Skip entry jika file path tidak exist, warning ke stderr
- **Save**: Tulis queue entries ke file
- **Delete**: Hapus file .m3u

### Visualizer (visualizer/)
- **7 modes**: Off, Bars, Radial, Wave, MirrorBars, Pulse, DynamicFrequency
- **FFT**: rustfft, Hann window, **adaptive size** 512-4096 (berdasarkan sample rate)
- **Filter**: Logarithmic bin mapping 20Hz–20kHz, temporal smoothing (0.35 blend)
- **Animation**: Gravity 0.002, peak hold 8 ticks, decay 0.01, rise speed 0.30
- **Colors**: Themed gradient low→mid→high→white via `visualizer_color_themed()`

### UI Visualizer (visualizer/render)
- **Dipisah** dari ui.rs (sebelumnya 1.337 LOC inline, sekarang 311 LOC sendiri)
- **5 renderers**: Bars (incl. Mirror/Dynamic), Wave, Radial, Pulse, Off
- **Shared**: style helper functions (style, bold, rgb, BLOCK_CHARS) didefinisikan lokal

### YouTube (youtube/)
- **Backend**: Trait-based (`YouTubeBackend`), dengan `UnavailableBackend` graceful fallback
- **Detection**: Cek yt-dlp version, ffmpeg, test format JSON — semuanya runtime
- **Search**: `yt-dlp --flat-playlist -J ytsearchN:<query>` → parse JSON
- **Download**: `yt-dlp -x --audio-format mp3 --audio-quality 0` ke /tmp/ atau ~/Music/YouTube/
- **Video**: Spawn mpv/VLC subprocess, fallback otomatis
- **Security**: ✅ args array (not shell string), ✅ no shell injection

### UI (ui/)
- **4 pages**: Playlist, Browser (Tab 2), YouTube (Tab 3), Help (Tab 4)
- **Navigation**: Tab/1-4 switch page, ↑↓/j k navigate, Enter select, Backspace/Esc back
- **Now Playing**: title, artist, album, elapsed/total, queue pos, cover art indicator, visualizer/shuffle/repeat status
- **Themes**: 5 tema — Default, Nord, Dracula, Catppuccin, Tokyo Night (cycle via T)
- **Mouse**: Click-to-seek di progress bar, scroll untuk volume
- **Help page**: Semua keyboard shortcut dalam satu halaman

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `q` / `Q` | Quit |
| `Tab`, `1`-`4` | Switch page |
| `↑`/`↓` / `j`/`k` | Navigate |
| `Space` | Play/Pause |
| `s` / `S` | Stop |
| `n`/`>` / `p`/`<` | Next/Prev track |
| `←` / `→` | Seek backward/forward 5s |
| `+`/`=` / `-` | Volume up/down |
| `a` / `A` | Add to queue |
| `d` / `D` / `Del` | Remove from queue / Download YouTube |
| `c` / `C` | Clear queue |
| `z` / `Z` | Toggle shuffle |
| `r` / `R` | Cycle repeat Off/All/One |
| `v` / `V` | Cycle visualizer / Play YouTube video |
| `t` / `T` | Cycle theme |
| `y` / `Y` | Save playlist |
| `L` | Load playlist picker |
| `Alt+C` | Open cover art (external viewer) |
| `Enter` (EQ) | Toggle EQ on/off |
| `E` | Toggle Equalizer page |
| `E` / `Esc` (EQ page) | Close EQ page |
| `↑↓` / `hj` (EQ page) | Select EQ band |
| `←→` / `hl` (EQ page) | Adjust gain ±1 dB |
| `R` (EQ page) | Reset EQ to flat |
| `Space` (EQ page) | Toggle EQ on/off |
| `Enter` | Select / Play |
| `Esc` / `Backspace` | Back / Cancel |

---

## Code Quality Analysis

### ✅ Strengths
1. **Arsitektur bersih** — Module separation of concerns, player/queue/visualizer independent
2. **Error handling** — anyhow + context untuk error messages
3. **Thread safety** — Arc\<Mutex\> untuk sample ring buffer + YouTube download shared state
4. **Audio capture** — SampleSource interceptor pattern (Iterator + Source trait) elegan
5. **YouTube fallback** — Trait-based backend dengan UnavailableBackend graceful degradation
6. **FFT visualizer** — Logarithmic bin mapping, peak hold/decay, temporal smoothing
7. **Library polling** — Background changed-file detection tanpa blocking
8. **Mouse support** — Click-to-seek dengan coordinate mapping
9. **Dead code cleaned** — Tidak ada `#[allow(dead_code)]`, tidak ada fungsi tidak terpakai
10. **Config persistent** — ~/.config/tmusic10/config.toml dengan auto-create default
11. **Desktop notifications** — notify-send otomatis saat track berganti
12. **Cover art** — Extract + cache + external viewer via Alt+C
13. **Test coverage** — 47 unit test across 7 modules

### 🔒 Security Review
- **Shell injection:** ✅ Tidak ada — semua argumen via `Command::new().args()` bukan shell string
- **Path traversal:** ✅ Aman — browser.rs path dari filesystem, bukan user input
- **Input sanitasi:** ⚠️ Input binding langsung ke yt-dlp arg — tapi args array otomatis escape
- **URL handling:** ⚠️ URL dari search results dipakai langsung — risiko SSRF minimal (yt-dlp handle)
- **Unsafe code:** ✅ Tidak ada `unsafe` di kode aplikasi (kecuali libc::dup2 di main.rs untuk suppress ALSA)

### 📊 Complex Functions (High Cyclomatic Complexity)
1. `app/service.rs:yt_submit_input()` — 60+ lines, nested match, branch kompleks (search vs URL)
2. `visualizer/fft.rs:update()` — 120 lines, multi-mode FFT processing + state machine
3. `app/service.rs:tick()` — Audio capture + visualizer + library poll + auto-next + notification

---

## Refactoring History

| Item | Sebelum | Sesudah |
|------|---------|---------|
| Clippy warnings | 22 style warnings | **0** |
| Dead code | `add()`, `add_many()`, `playlist_dir()`, `is_enabled()`, `num_bars()` | **Semua dihapus** |
| `#[allow(dead_code)]` | 7 annotations | **0** |
| Metadata FLAC/OGG/WAV/M4A | Unknown untuk non-MP3 | `metaflac` untuk FLAC, `id3` untuk OGG/WAV/M4A |
| Playlist path | `~/.tmusic10_playlists/` | `~/Music/playlists/` |
| Library cache | `~/.tmusic10_playlists/library.json` | `~/.cache/tmusic10/library.json` |
| Shuffle seed | `SystemTime::now()` (tidak reproducible) | Hash path entry pertama |
| FFT size | Hardcoded 1024 | Adaptive 512-4096 based sample rate |
| Unit tests | 0 | **63** (queue, player, visualizer, playlist, config, cover_art, playlist) |
| Config file | Tidak ada | `~/.config/tmusic10/config.toml` (theme, volume, visualizer, notif) |
| Notifications | Tidak ada | notify-send otomatis saat track ganti |
| Cover art | Tidak ada | Extract ID3/FLAC → cache → Alt+C viewer |
| ui.rs size | 1.337 LOC | ~1.100 LOC (split into ui/ folder) |
| player.rs size | 607 LOC | ~670 LOC (split into player/ folder) |
| app.rs size | 1.062 LOC | ~1.020 LOC (split into app/ folder) |
| visualizer.rs + ui_visualizer.rs | 795 LOC | ~610 LOC (merged into visualizer/) |
| Modularitas V2 (T-52 s.d. T-82) | 17 flat files | 15 folders + 4 flat files (maks 500 LOC/file) |
| Clippy warnings | 8 dead-code | **4** dead-code (setelah parser internal) |
| Git repo | Tidak ada | ✅ Initial commit |

---

## Rekomendasi Selanjutnya (Belum Dilakukan)

1. **MPRIS Properties** — Implementasi properti MPRIS (Volume, Metadata, PlaybackStatus) via `#[zbus(property)]` untuk kompatibilitas playerctl
2. **Rebind UI** — UI interaktif untuk merebind shortcut (saat ini config manual di config.toml)
3. **Pipewire explicit** — Menggunakan crate `pipewire` untuk audio backend native (kompleks, benefit minimal)
4. **Inline cover inline di UI** — Render cover art langsung di panel Now Playing via kitty/sixel
5. **Spotify / Last.fm scrobbling** — Integration dengan API eksternal
6. **Android app remote** — Remote control via jaringan
