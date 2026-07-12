# Task List: TMusic10

## Modul 1: Audio Playback

**T-01: Implementasi Play/Pause/Stop** ✅ Done
- Deskripsi: Fungsi play file lokal via rodio, pause resume, stop playback, handle error jika file tidak bisa diputar
- Prioritas: High
- File: src/player.rs

**T-02: Seek & Progress Bar** ✅ Done
- Deskripsi: Implementasi seek ke posisi tertentu (detik), update progress bar real-time
- Prioritas: High
- Dependensi: T-01
- File: src/player.rs, src/ui.rs

**T-03: Volume Control** ✅ Done
- Deskripsi: Set volume 0-100% via keyboard +/- dan mouse scroll
- Prioritas: Mid
- Dependensi: T-01
- File: src/player.rs, src/ui.rs

**T-04: ID3 Metadata Parsing** ✅ Done
- Deskripsi: Parse ID3 tags (title, artist, album) dari file audio untuk ditampilkan di Now Playing
- Prioritas: Mid
- File: src/player.rs

**T-05: Multi-format Support** ✅ Done
- Deskripsi: Pastikan MP3, FLAC, WAV, OGG, M4A bisa diputar tanpa error
- Prioritas: High
- Dependensi: T-01
- File: src/player.rs

---

## Modul 2: YouTube Integration

**T-06: YouTube Search** ✅ Done
- Deskripsi: Panggil yt-dlp search query, parse JSON response, tampilkan hasil
- Prioritas: High
- File: src/youtube.rs, src/ui.rs

**T-07: Play YouTube Audio** ✅ Done
- Deskripsi: Download YouTube ke /tmp/ via yt-dlp, putar via rodio, auto-clean setelah selesai
- Prioritas: High
- Dependensi: T-06
- File: src/youtube.rs

**T-08: Download YouTube Audio** ✅ Done
- Deskripsi: Simpan audio YouTube permanen ke ~/Music/YouTube/ dengan format terbaik
- Prioritas: Mid
- Dependensi: T-06
- File: src/youtube.rs

**T-09: Play YouTube Video** ✅ Done
- Deskripsi: Spawn mpv/VLC untuk putar video YouTube, fallback jika salah satu tidak ada
- Prioritas: Mid
- Dependensi: T-06
- File: src/youtube.rs

**T-10: Enter URL YouTube** ✅ Done
- Deskripsi: Input URL manual dari user, play audio langsung tanpa search
- Prioritas: Low
- Dependensi: T-07
- File: src/youtube.rs, src/ui.rs

---

## Modul 3: Visualizer

**T-11: FFT Spectrum Analysis** ✅ Done
- Deskripsi: Capture PCM samples dari audio stream, proses FFT via rustfft, logarithmic bin mapping (20Hz-20kHz), peak hold + decay smoothing
- Prioritas: High
- File: src/visualizer.rs

**T-12: Bars Mode** ✅ Done
- Deskripsi: Render vertical bars berdasarkan frekuensi, smooth animation
- Prioritas: High
- Dependensi: T-11
- File: src/visualizer.rs, src/ui.rs

**T-13: Radial Mode** ✅ Done
- Deskripsi: Visualizer circular (radial) dari data FFT
- Prioritas: Mid
- Dependensi: T-11
- File: src/visualizer.rs

**T-14: Wave Mode** ✅ Done
- Deskripsi: Render waveform dari PCM samples
- Prioritas: Mid
- Dependensi: T-11
- File: src/visualizer.rs

**T-15: Mirror Bars Mode** ✅ Done
- Deskripsi: Bars symmetric (mirror) — kiri dan kanan
- Prioritas: Low
- Dependensi: T-11
- File: src/visualizer.rs

**T-16: Pulse Mode** ✅ Done
- Deskripsi: Visualizer pulse/bubble berdasarkan amplitudo
- Prioritas: Low
- Dependensi: T-11
- File: src/visualizer.rs

**T-17: Dynamic Frequency Mode** ✅ Done
- Deskripsi: Frekuensi dinamis yang bergerak sesuai spektrum
- Prioritas: Low
- Dependensi: T-11
- File: src/visualizer.rs

**T-18: Cycle Visualizer Mode** ✅ Done
- Deskripsi: Tombol V toggle/cycle 7 mode visualizer, tampilkan mode aktif
- Prioritas: Mid
- Dependensi: T-12 s.d. T-17
- File: src/app.rs, src/ui.rs

---

## Modul 4: Playlist & Library

**T-19: Browser Folder Tree** ✅ Done
- Deskripsi: Navigasi folder ~/Music/ dengan tree expandable/collapsible
- Prioritas: High
- File: src/browser.rs, src/ui.rs

**T-20: Queue Management** ✅ Done
- Deskripsi: Add (A), remove (D/Del), clear (C) queue, tampilkan current track
- Prioritas: High
- File: src/queue.rs, src/ui.rs

**T-21: Shuffle & Repeat Mode** ✅ Done
- Deskripsi: Toggle shuffle (random), repeat Off/All/One
- Prioritas: Mid
- Dependensi: T-20
- File: src/queue.rs

**T-22: Save Playlist (.m3u)** ✅ Done
- Deskripsi: Simpan queue ke file .m3u di ~/Music/playlists/
- Prioritas: Mid
- Dependensi: T-20
- File: src/playlist.rs

**T-23: Load Playlist (.m3u)** ✅ Done
- Deskripsi: Load file .m3u pilihan, isi queue
- Prioritas: Mid
- Dependensi: T-20
- File: src/playlist.rs

**T-24: Library Scanner + Cache** ✅ Done
- Deskripsi: Scan recursive ~/Music/, filter file audio, simpan cache JSON, skip jika cache fresh
- Prioritas: High
- File: src/library.rs

---

## Modul 5: UI & Theme

**T-25: Multi-Page Navigation** ✅ Done
- Deskripsi: 4 halaman (Playlist/Browser/YouTube/Help), switch via Tab / 1-4, state per page preserved
- Prioritas: High
- File: src/app.rs, src/ui.rs

**T-26: Now Playing Panel** ✅ Done
- Deskripsi: Tampilkan title, artist, album, elapsed/total time, queue position, visualizer/shuffle/repeat status
- Prioritas: High
- Dependensi: T-04
- File: src/ui.rs

**T-27: Theme System (5 Themes)** ✅ Done
- Deskripsi: 5 tema: Default/Nord/Dracula/Catppuccin/Tokyo Night, cycle via T key
- Prioritas: Mid
- File: src/theme.rs, src/ui.rs

**T-28: Mouse Support** ✅ Done
- Deskripsi: Click-to-seek di progress bar, mouse scroll untuk volume/navigasi
- Prioritas: Low
- File: src/main.rs, src/ui.rs

**T-29: Help Page** ✅ Done
- Deskripsi: Tampilkan semua keyboard shortcut dalam satu halaman
- Prioritas: Low
- File: src/ui.rs

**T-30: Event Loop & CLI Args** ✅ Done
- Deskripsi: Main loop handle input, terminal setup/restore, CLI args (theme, visualizer off, dll)
- Prioritas: High
- File: src/main.rs

---

## Modul 6: Refactoring & Technical Debt

**T-31: Cleanup Dead Code** 🔄
- Deskripsi: Hapus fungsi dead: queue.rs `add()`, `add_many()`, playlist.rs `playlist_dir()`, visualizer.rs `is_enabled()`, `num_bars()`. Hapus `#[allow(dead_code)]` yang sudah tidak perlu
- Prioritas: Mid
- File: src/queue.rs, src/playlist.rs, src/visualizer.rs

**T-32: Fix Clippy Warnings** 🔄
- Deskripsi: Perbaiki 22 clippy style warnings: manual_clamp, unneeded return, sort_by_key, identical if blocks, stripping suffix, collapsing if, &mut Vec → slice
- Prioritas: Low
- File: Semua src/*.rs

**T-33: FLAC Metadata Support** 🔄
- Deskripsi: Tambah parsing ID3/FLAC metadata untuk format FLAC, OGG, WAV, M4A (tidak hanya MP3). Gunakan symphonia atau metaflac crate
- Prioritas: Mid
- File: src/player.rs, src/library.rs

**T-34: Fix Playlist Path** 🔄
- Deskripsi: Ubah playlist save path dari `~/.tmusic10_playlists/` ke `~/Music/playlists/` (konsisten dengan README dan YouTube download path)
- Prioritas: Low
- File: src/playlist.rs

**T-35: Shuffle Seed dari Track ID** 🔄
- Deskripsi: Gunakan track ID / hash current path sebagai shuffle seed agar konsisten per session, bukan time-based
- Prioritas: Low
- File: src/queue.rs

**T-36: Adaptive FFT Size** 🔄
- Deskripsi: Dynamic FFT window size berdasarkan sample rate input (bukan hardcoded 1024)
- Prioritas: Low
- File: src/visualizer.rs

**T-37: Init Git Repository** 🔄
- Deskripsi: Init git + .gitignore, commit semua file sebagai initial commit
- Prioritas: Low
- File: (new)

**T-38: Add Unit Tests** 🔄
- Deskripsi: Unit test untuk Queue (shuffle, repeat, next/prev), Player state, Visualizer edge cases, Playlist save/load
- Prioritas: Mid
- File: src/queue.rs, src/player.rs, src/visualizer.rs, src/playlist.rs
