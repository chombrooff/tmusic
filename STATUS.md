# STATUS PROYEK — TMusic10 With MPV LINUX

> Terminal music player dengan antarmuka ncmpcpp-style — putar audio lokal, cari YouTube, & tonton video langsung dari terminal.

**Versi:** 1.0.0  
**Bahasa:** Rust (edition 2021)  
**Platform:** Linux  
**Lisensi:** MIT

---

## Ringkasan Isi Proyek

```
Tmusic10 With MPV LINUX/
├── Cargo.toml          # Konfigurasi build & dependencies
├── Cargo.lock          # Lock file dependencies
├── README.md           # Dokumentasi lengkap (EN)
├── GITHUB_README.md    # Dokumentasi untuk GitHub
├── install.sh          # Script instalasi otomatis
├── uninstall.sh        # Script uninstall
├── target/             # Build artifacts
└── src/
    ├── main.rs         # Entry point, event loop, handler keyboard & mouse
    ├── app.rs          # State utama aplikasi (App struct), navigasi, workflow YouTube
    ├── browser.rs      # Folder browser untuk ~/Music
    ├── library.rs      # Scanner library musik + cache JSON
    ├── player.rs       # Engine audio (rodio), parsing ID3 tags, sampel visualizer
    ├── queue.rs        # Antrian putar dengan shuffle & repeat
    ├── playlist.rs     # Save/load playlist (.m3u)
    ├── theme.rs        # 5 tema warna: Default, Nord, Dracula, Catppuccin, Tokyo Night
    ├── ui.rs           # Rendering TUI (ratatui) — seluruh antarmuka
    ├── visualizer.rs   # FFT spectrum visualizer real-time (7 mode)
    └── youtube.rs      # Search YouTube, download audio, putar video via mpv/VLC
```

## Fitur Utama

| Fitur | Status |
|-------|--------|
| Putar audio lokal (MP3, FLAC, WAV, OGG, M4A) | ✅ Selesai |
| Progress bar dengan click-to-seek (mouse) | ✅ Selesai |
| Kontrol volume (+/- keyboard & scroll mouse) | ✅ Selesai |
| Shuffle & Repeat (Off / All / One) | ✅ Selesai |
| Search YouTube dari terminal | ✅ Selesai |
| Download audio YouTube ke ~/Music/YouTube/ | ✅ Selesai |
| Putar video YouTube via mpv/VLC | ✅ Selesai |
| Audio Visualizer 7 mode (FFT real-time) | ✅ Selesai |
| Manajemen playlist (.m3u) | ✅ Selesai |
| Library browser dengan folder tree | ✅ Selesai |
| 5 tema warna | ✅ Selesai |
| CLI argument `--visualizer` | ✅ Selesai |
| Install script otomatis | ✅ Selesai |
| Uninstall script | ✅ Selesai |

## Dependencies Eksternal

- **Rust** (wajib) — toolchain untuk build
- **alsa-lib** (wajib) — library audio Linux
- **yt-dlp** (opsional) — untuk search & download YouTube
- **ffmpeg** (opsional) — untuk konversi audio YouTube
- **mpv / vlc** (opsional) — untuk putar video YouTube

## Cara Menjalankan

```bash
# Build & run (tanpa install)
cargo run --release

# Atau dengan visualizer tertentu
cargo run --release -- --visualizer bars

# Install ke sistem
./install.sh
```

## Catatan untuk Pengembangan

- Gunakan `cargo build` untuk kompilasi debug, `cargo build --release` untuk produksi.
- Semua state aplikasi dikelola di `App` struct (`app.rs`).
- Event loop dan input handling di `main.rs`.
- Render TUI di `ui.rs` — layout dibagi: tab bar, body, player bar, hints.
- Visualizer menggunakan FFT via `rustfft`, sampel audio dijembatani dari rodio.
- YouTube menggunakan `yt-dlp` sebagai subprocess (CLI eksternal).
- Library cache disimpan di `~/.tmusic10_playlists/library.json`.
- Playlist disimpan di `~/.tmusic10_playlists/`.

## Yang Perlu/Mungkin Ditambahkan

- Dukungan Spotify / streaming lain
- Equalizer audio
- Dukungan keyboard multimedia
- Sinkronisasi lintas perangkat
- GUI desktop
- Dukungan Windows/macOS

## 🔴 PIN: Keterbatasan Adaptasi yt-dlp

**Prioritas:** Sedang  
**Status:** 🟡 Deteksi + fallback sudah selesai, tapi adaptasi otomatis belum

### ✅ Sudah Dilakukan
- **Runtime detection** di `detect_backend()` (`youtube.rs:218-259`)
  - Cek yt-dlp & ffmpeg tersedia saat startup
  - Test format JSON dengan search minimal → jika parsing gagal, fallback graceful
- **Graceful fallback**
  - Jika yt-dlp bermasalah: fitur YouTube nonaktif, UI tampilkan peringatan
  - Fitur lain (putar lokal, visualizer, dll) tetap jalan normal
- **Isolasi kode**
  - Semua interaksi yt-dlp di belakang trait `YouTubeBackend` — perubahan cukup di satu file

### ❌ Belum Dilakukan (Perlu Nanti)
- **Adaptasi otomatis** — jika format JSON yt-dlp berubah, aplikasi hanya fallback, tidak bisa menyesuaikan parsing sendiri
- **Strategi multi-versi** — belum ada mekanisme coba beberapa format JSON

### 💡 Ide Solusi ke Depan
1. **Versi pinning** — bundle yt-dlp versi tertentu bersama binary (flatpak/container/submodule)
2. **Parsing multi-versi** — coba 2-3 struktur JSON berbeda hingga salah satu cocok
3. **Parser terpisah** — ekstrak semua logic parsing ke modul sendiri agar mudah di-patch tanpa rebuild seluruh app

## 🔴 PIN: Whisper STT + Ollama Translate

**Prioritas:** Rendah  
**Status:** 🔴 Belum dimulai — ide fitur, perlu arsitektur baru

### Ringkasan
Tambahkan fitur transkripsi audio (film, podcast, lagu, YouTube) via **Whisper** lokal, lalu translate/summarize via **Ollama** (Qwen/Llama).

### Kenapa Arsitektur Saat Ini Mendukung

| Sudah Ada | Manfaat |
|-----------|---------|
| `YouTubeBackend` trait | Pola sama bisa dipakai untuk `WhisperBackend` / `TranslateBackend` |
| Thread spawning (download) | Bisa复用 untuk transkripsi berat |
| Pipeline audio rodio | Bisa ambil file audio untuk Whisper |
| `detect_backend()` pattern | Bisa deteksi ketersediaan `whisper.cpp` + `ollama` |

### Arsitektur yang Direkomendasikan

```
User pilih "Transcribe" di menu → pilih audio/file/video
    ↓
Whisper (local via whisper.cpp / faster-whisper)
    ↓ output SRT/VTT
Ollama Qwen/Llama (via http://localhost:11434)
    ↓ translate + summarization
Tampilkan di panel baru (Page ke-5)
```

### Saran Model

| Kebutuhan | Rekomendasi |
|-----------|-------------|
| **STT** | `whisper.cpp` atau `faster-whisper` (CPU/GPU) |
| **Translate EN→ID** | Qwen 2.5 7B via Ollama |
| **Lirik lagu** | Whisper + Qwen (transkrip + pisah spare time) |
| **Summarize podcast** | Qwen 2.5 / Llama 3.2 via Ollama |

### Kendala Utama

| # | Kendala | Catatan |
|---|---------|---------|
| 1 | Whisper via subprocess | Sama seperti yt-dlp — `whisper.cpp` CLI, atau `whisper-rs` crate |
| 2 | GPU/CPU berat | Transkripsi harus di thread terpisah agar UI tidak nge-lag |
| 3 | Ollama harus running | Perlu `ollama serve` di background + detection startup |

---

Jika ingin mengubah atau menambahkan fitur, cukup beri tahu saya dan saya akan membaca file ini sebagai referensi.
