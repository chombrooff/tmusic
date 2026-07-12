# Tech Spec: TMusic10

## 📄 BAGIAN 1: Tech Stack & Arsitektur

### Tech Stack
| Layer | Technology | Version |
|-------|------------|---------|
| Language | Rust | 2021 edition |
| UI Framework | ratatui + crossterm | 0.29 / 0.28 |
| Audio Engine | rodio | 0.19 |
| FFT Visualizer | rustfft | 6.0 |
| Metadata | id3 | 1.4 |
| Serialization | serde + serde_json | 1.x |
| YouTube | yt-dlp (eksternal) | latest |
| Video Player | mpv / VLC (eksternal) | latest |
| Build Tool | cargo | stable |
| Storage | File system (JSON cache + .m3u) | — |

### Arsitektur Sistem
```
Terminal (stdout)
    ↓
ratatui (TUI rendering) ←→ crossterm (input/event)
    ↓
App State (app.rs)
    ├── Player (player.rs) → rodio → ALSA/PulseAudio
    ├── Visualizer (visualizer.rs) → rustfft → PCM stream
    ├── Queue (queue.rs) → Vec<Song>
    ├── Playlist (playlist.rs) → .m3u files
    ├── Browser (browser.rs) → ~/Music/
    ├── Library (library.rs) → JSON cache
    └── YouTube (youtube.rs) → yt-dlp (subprocess)
```

### Struktur Folder
```
src/
├── main.rs          # Event loop, terminal setup, CLI args
├── app.rs           # App state, actions, page management
├── browser.rs       # Music folder browser
├── library.rs       # Library scanner + JSON cache
├── player.rs        # Audio engine (rodio) + ID3
├── playlist.rs      # .m3u save/load
├── queue.rs         # Queue + shuffle + repeat
├── theme.rs         # 5 color themes
├── ui.rs            # TUI rendering (ratatui)
├── visualizer.rs    # FFT spectrum (rustfft)
└── youtube.rs       # YouTube search, download, video
```

### Justifikasi
- **Rust:** Performance + safety, cocok untuk audio real-time processing
- **ratatui:** TUI framework paling mature di ekosistem Rust
- **rodio:** Audio playback multi-format via satu API
- **File-based:** Desktop app offline, tidak perlu database server

---

## 📄 BAGIAN 2: Database Design

### Ringkasan Database
| Item | Detail |
|------|--------|
| Database | Tidak ada (file-based) |
| Storage Format | JSON cache + .m3u playlist |
| Pendekatan | File system dengan serialisasi JSON |
| Tools Migrasi | Tidak diperlukan |

### Entity Overview

| Entity | Key Fields | Relasi |
|--------|-----------|--------|
| **Song (metadata)** | path, title, artist, album, duration, format | → Queue (disimpan di memory) |
| **Queue** | Vec\<Song\>, current_index, shuffle_mode, repeat_mode | → Playlist (.m3u) |
| **Playlist (.m3u)** | file path, list of song paths | File-based |
| **Library Cache** | JSON: daftar Song dari scan ~/Music/ | Cache file |

### Cache Structure (`~/.cache/tmusic10/library.json`)
```json
{
  "scanned_at": "ISO8601",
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

### Playlist Structure (`~/Music/playlists/*.m3u`)
Standard .m3u format — satu baris per path file.

### Index Strategy
Tidak ada database relasional. Pencarian file via filesystem + in-memory Vec filtering.

---

## 📄 BAGIAN 3: Interface Design

### Interface: TUI (Terminal User Interface)
Lapisan UI melalui ratatui + crossterm — input keyboard/mouse → action → render.

### Internal Module API (Rust traits/structs)

| Method | Module | Description |
|--------|--------|-------------|
| `play(path)` | `player.rs` | Putar file audio via rodio |
| `pause()` | `player.rs` | Jeda playback |
| `stop()` | `player.rs` | Hentikan playback |
| `next()` | `queue.rs` | Skip ke lagu berikutnya |
| `previous()` | `queue.rs` | Kembali ke lagu sebelumnya |
| `seek(seconds)` | `player.rs` | Lompat ke posisi tertentu |
| `volume(level)` | `player.rs` | Set volume (0-100) |
| `add_to_queue(song)` | `queue.rs` | Tambah lagu ke antrian |
| `remove_from_queue(index)` | `queue.rs` | Hapus dari antrian |
| `clear_queue()` | `queue.rs` | Kosongkan antrian |
| `save_playlist(name)` | `playlist.rs` | Simpan queue ke .m3u |
| `load_playlist(path)` | `playlist.rs` | Muat .m3u ke queue |
| `search_youtube(query)` | `youtube.rs` | Cari video YouTube |
| `play_youtube(url)` | `youtube.rs` | Putar audio YouTube |
| `download_youtube(url)` | `youtube.rs` | Download audio YouTube |
| `play_video(url)` | `youtube.rs` | Putar video di mpv/VLC |
| `scan_library()` | `library.rs` | Scan ~/Music/ |
| `browser_open(path)` | `browser.rs` | Buka folder di browser tree |
| `get_spectrum()` | `visualizer.rs` | Ambil data FFT real-time |
| `cycle_visualizer()` | `visualizer.rs` | Ganti mode visualizer |
| `cycle_theme()` | `theme.rs` | Ganti tema warna |

### Event → Action Mapping (Keyboard/Mouse)

| Event Input | Action | Module |
|-------------|--------|--------|
| `Space` | Play/Pause toggle | player |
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
| `Mouse click` (progress bar) | Seek | player |
| `Mouse scroll` | Volume / Navigasi | player / browser |

---

## 📄 BAGIAN 4: Alur Logika & Business Rules

### Alur Pemutaran Lokal
1. User navigasi di browser → pilih file/folder → Enter
2. app.rs kirim path ke queue.rs → set sebagai current
3. queue.rs kirim sinyal ke player.rs → rodio load & decode file
4. player.rs stream audio ke sound device (ALSA/PulseAudio)
5. visualizer.rs ambil PCM samples → rustfft proses FFT → render
6. ui.rs update Now Playing panel (ID3 metadata dari player.rs)
7. Saat lagu selesai → queue.rs auto next (sesuai repeat/shuffle mode)

### Alur YouTube
1. User buka YouTube page (Tab/3) → pilih "Search YouTube"
2. Input query → app.rs panggil youtube.rs → spawn yt-dlp subprocess
3. yt-dlp return JSON → youtube.rs parse → tampilkan hasil di UI
4. User pilih hasil:
   - **Enter (play audio):** yt-dlp stream URL → rodio playback via /tmp/
   - **D (download):** yt-dlp download ke ~/Music/YouTube/
   - **V (video):** spawn mpv dengan URL
5. Audio download di-cache di /tmp/tmusic10-youtube/, auto-clean setelah playback selesai

### Alur Queue & Playlist
1. **Add:** User di browser tekan A → song path masuk ke Vec\<Song\> queue
2. **Remove:** User di queue tekan D/Del → song dihapus dari Vec
3. **Save:** Tekan Y → playlist.rs serialize queue paths ke .m3u
4. **Load:** Tekan L → file picker → playlist.rs parse .m3u → queue diisi
5. **Shuffle:** Queue di-randomize, history tetap track
6. **Repeat:** Off (stop setelah habis) / All (repeat queue) / One (repeat current)

### Business Rules
- Volume range 0-100%, default 70%
- Seek hanya aktif saat sedang play
- File non-audio di-skip saat scan library
- yt-dlp timeout 30 detik untuk setiap request
- Library cache JSON di-refresh hanya jika Ctrl+R atau scan ulang
- YouTube download path: ~/Music/YouTube/{title}.{ext}
- Visualizer nonaktif saat tidak ada lagu diputar
- Theme persist di session saja (default reset ke Default)

---

## 📄 BAGIAN 5: Keamanan, Performa, & Deployment

### Keamanan
- **No network listener** — pure TUI, tidak ada port terbuka
- **Sanitasi input** — URL/query ke yt-dlp di-escape untuk cegah shell injection
- **File path sanitasi** — cegah path traversal di file browser
- **No telemetry** — zero data collection
- **Temporary file cleanup** — /tmp/ youtube cache auto-hapus

### Performa
- **Event loop non-blocking** — input handling tidak nge-block audio
- **FFT di thread terpisah** — visualizer tidak ganggu rendering UI
- **Library cache JSON** — scan ulang hanya saat Ctrl+R atau first run
- **Lazy loading** — file audio hanya di-decode saat akan diputar
- **Rendering rate** — UI update 16ms (~60fps) via crossterm sync

### Deployment
| Metode | Command |
|--------|---------|
| Build & install | `cargo install --path .` |
| Install script | `./install.sh` (auto install dependensi + build) |
| Run langsung | `cargo run --release` |
| Uninstall | `./uninstall.sh` atau `cargo uninstall tmusic10` |

### Future Distribution
- AUR (Arch Linux) — `.PKGBUILD`
- .deb (Debian/Ubuntu) — via cargo-deb
- AppImage — via cargo-appimage
- Homebrew (Linuxbrew) — formula

### Development Setup
```bash
# Dependencies
sudo apt install libasound2-dev pkg-config yt-dlp ffmpeg mpv

# Run
cargo run --release
```
