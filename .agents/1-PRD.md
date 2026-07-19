# PRD: TMusic10

## 📄 BAGIAN 1: Visi & Tujuan Produk

### Visi Produk
Menjadi terminal music player paling elegan, kaya fitur, dan modern untuk Linux — menggabungkan pemutaran lokal, integrasi YouTube, dan visualizer real-time dalam satu TUI yang responsif.

### Tujuan Utama
1. **Pemutaran super nyaman** — Navigasi cepat, progress bar click-to-seek, shortcut intuitif.
2. **Integrasi YouTube seamless** — Cari, putar, download, dan tonton video tanpa buka browser.
3. **Visualizer memukau** — 7 mode FFT real-time yang bikin denger musik makin immersive.
4. **Manajemen playlist lengkap** — Queue dinamis, save/load .m3u, browser folder library.
5. **Ringan & cepat** — Tetap responsif di terminal, tanpa bloat, cocok untuk low-resource setup.

### Value Proposition
- **All-in-one terminal** — putar lagu lokal + YouTube + visualizer, nggak perlu buka app lain
- **Elegan di dalam terminal** — TUI ncmpcpp-style dengan 5 tema warna, smooth animations
- **Zero GUI bloat** — cocok untuk dev, minimalis, dan pengguna keyboard-centric

---

## 📄 BAGIAN 2: User Persona

### Persona 1: Raka — Developer Minimalis
- **Usia/Pekerjaan:** 24 tahun, Backend Developer
- **Level Teknis:** Mahir
- **Tujuan:** Mendengarkan musik sambil coding tanpa meninggalkan terminal
- **Pain Points:** GUI player berat, gangguan visual, harus alt-tab terus
- **Motivasi:** Ingin workflow tetap di terminal, cepat, shortcut-based

### Persona 2: Sari — Melomane Estetik
- **Usia/Pekerjaan:** 28 tahun, Desainer Grafis
- **Level Teknis:** Menengah
- **Tujuan:** Nikmati lagu dengan visualizer keren, suka eksplor musik dari YouTube
- **Pain Points:** Bosan cover art doang, pengen visualizer yang estetik
- **Motivasi:** Visualizer 7 mode + tema warna yang cocok dengan suasana

---

## 📄 BAGIAN 3: User Stories

### Modul 1: Pemutaran Lokal
- Sebagai pengguna, saya ingin memutar file MP3/FLAC/WAV dari folder lokal, agar bisa dengerin koleksi musik saya.
- Sebagai pengguna, saya ingin melihat progress bar dan seek dengan klik/keyboard, agar bisa melompat ke bagian lagu.
- Sebagai pengguna, saya ingin mengatur volume dengan keyboard dan scroll, agar kontrol cepat.
- Sebagai pengguna, saya ingin shuffle dan repeat (Off/All/One), agar variasi putar sesuai mood.

### Modul 2: YouTube Integration
- Sebagai pengguna, saya ingin mencari YouTube dari dalam TUI, agar tidak perlu buka browser.
- Sebagai pengguna, saya ingin memutar audio YouTube langsung, agar bisa dengerin lagu yang belum ada di koleksi.
- Sebagai pengguna, saya ingin menyimpan audio YouTube ke folder lokal, agar bisa diputar offline.
- Sebagai pengguna, saya ingin menonton video YouTube di mpv/VLC dari terminal, agar fleksibel.

### Modul 3: Visualizer
- Sebagai pengguna, saya ingin melihat FFT visualizer real-time saat lagu diputar, agar pengalaman dengar lebih hidup.
- Sebagai pengguna, saya ingin mengganti mode visualizer (Bars/Radial/Wave/dll.), agar sesuai selera.
- Sebagai pengguna, saya ingin mematikan visualizer, agar hemat resource saat perlu fokus.

### Modul 4: Playlist & Library
- Sebagai pengguna, saya ingin browser folder musik dengan tree expandable, agar mudah navigasi koleksi.
- Sebagai pengguna, saya ingin mengatur queue (add/remove/reorder/clear), agar kontrol daftar putar.
- Sebagai pengguna, saya ingin menyimpan dan memuat playlist .m3u, agar tidak kehilangan urutan lagu.
- Sebagai pengguna, saya ingin auto-scan ~/Music, agar library selalu up-to-date.

---

## 📄 BAGIAN 4: Functional Requirements

### Modul 1: Pemutaran Audio

**FR-01: Play File Lokal**
- **Input:** Path file audio
- **Proses:** Decode via rodio, stream ke sound device
- **Output:** Audio terdengar, now playing terupdate
- **Aturan:** Support MP3/FLAC/WAV/OGG/M4A

**FR-02: Kontrol Pemutaran**
- **Input:** Keyboard (Space/S/N/P)
- **Proses:** Play, pause, stop, next, previous
- **Output:** Status playback berubah
- **Aturan:** Next/prev skip sesuai mode shuffle/repeat

**FR-03: Seek Progress Bar**
- **Input:** Klik mouse atau ←/→
- **Proses:** Hitung posisi baru, rodio seek
- **Output:** Lompat ke posisi lagu
- **Aturan:** Mouse click di progress bar = seek

**FR-04: Volume Control**
- **Input:** +/- atau mouse scroll
- **Proses:** Naik/turun 5%
- **Output:** Volume audio berubah
- **Aturan:** Range 0-100%

### Modul 2: YouTube Integration

**FR-05: Search YouTube**
- **Input:** Query teks
- **Proses:** Panggil yt-dlp search, parse JSON
- **Output:** Daftar hasil (judul, durasi, channel)
- **Aturan:** Maks 20 hasil

**FR-06: Play YouTube Audio**
- **Input:** Pilih hasil search / URL
- **Proses:** yt-dlp download ke /tmp/, rodio play
- **Output:** Audio YouTube diputar
- **Aturan:** Auto-clean /tmp/ setelah selesai

**FR-07: Download YouTube Audio**
- **Input:** Tekan D di hasil
- **Proses:** yt-dlp download ke ~/Music/YouTube/
- **Output:** File audio tersimpan permanen
- **Aturan:** Format terbaik (mp3/opus)

**FR-08: Play YouTube Video**
- **Input:** Tekan V di hasil
- **Proses:** Panggil mpv --ytdl-format=best
- **Output:** Video diputar di mpv
- **Aturan:** Fallback ke VLC jika mpv tidak ada

### Modul 3: Visualizer

**FR-09: FFT Spectrum Analysis**
- **Input:** PCM sample dari audio stream
- **Proses:** rustfft, logarithmic bin mapping
- **Output:** Data frekuensi real-time
- **Aturan:** Peak hold + decay smoothing

**FR-10: Mode Visualizer**
- **Input:** Tekan V siklus mode
- **Proses:** Render sesuai mode aktif
- **Output:** 7 mode: Bars/Radial/Wave/Mirror/Pulse/Dynamic/Off
- **Aturan:** Smooth animation, 60fps target

### Modul 4: Playlist & Library

**FR-11: Browser Folder**
- **Input:** Navigasi ↑/↓, Enter/Backspace
- **Proses:** Scan ~/Music/, tampilkan tree
- **Output:** File/folder terdaftar
- **Aturan:** Filter hanya file audio

**FR-12: Queue Management**
- **Input:** A (add), D (remove), C (clear)
- **Proses:** Manipulasi vector queue
- **Output:** Queue berubah, tampilan update
- **Aturan:** Drag via shortcut, visible current track

**FR-13: Save/Load Playlist**
- **Input:** Y (save), L (load)
- **Proses:** Write/read .m3u
- **Output:** Playlist tersimpan/termuat
- **Aturan:** Path ~/Music/playlists/

**FR-14: Library Scanner**
- **Input:** Ctrl+R
- **Proses:** Scan recursive ~/Music/, cache JSON
- **Output:** Library terupdate
- **Aturan:** Skip jika cache masih fresh

### Modul 5: UI & Theme

**FR-15: Multi-Page Navigation**
- **Input:** Tab / 1-4
- **Proses:** Toggle page (Playlist/Browser/YouTube/Help)
- **Output:** Halaman aktif berganti
- **Aturan:** State per page preserved

**FR-16: Theme System**
- **Input:** Tekan T
- **Proses:** Cycle ke theme berikutnya
- **Output:** Warna UI berubah
- **Aturan:** 5 tema: Default/Nord/Dracula/Catppuccin/Tokyo Night

**FR-17: Now Playing Panel**
- **Input:** (otomatis)
- **Proses:** Tampilkan metadata lagu aktif
- **Output:** Title, artist, album, elapsed/total, status
- **Aturan:** Parse ID3 tag

**FR-18: Mouse Support**
- **Input:** Klik, scroll
- **Proses:** crossterm event mouse
- **Output:** Seek klik, scroll volume/navigasi
- **Aturan:** Enable/disable via arg

---

## 📄 BAGIAN 5: Non-Functional Requirements

### Performa
- Startup < 500ms
- API yt-dlp response < 3 detik
- FFT visualizer 60 FPS stabil
- Rodio playback tanpa dropout
- Library scan 10.000 lagu < 5 detik

### Keamanan
- Tidak ada autentikasi (offline player)
- File download hanya di ~/Music/ dan /tmp/
- Path sanitasi untuk input URL/file
- No telemetry, no data leak

### Skalabilitas
- Support library hingga 50.000 lagu
- Queue tidak terbatas
- Cache library JSON ringan

### Usability
- Keyboard-first, mouse sebagai opsi
- Full keyboard shortcut (Vim-style j/k)
- Responsif di terminal 80x24 ke atas
- Bahasa Indonesia/Inggris (default)
- Warna truecolor + fallback 256

### Kompatibilitas
- Linux (utama), support ALSA/PulseAudio
- Terminal: Alacritty, Kitty, Ghostty, GNOME Terminal, Konsole
- Dependencies minimal: yt-dlp, ffmpeg, mpv (opsional)

---

## 📄 BAGIAN 6: Out of Scope & Dependensi

### Out of Scope (V2+)
- Equalizer grafis
- Streaming Spotify/Apple Music
- Lyrics lirik real-time
- Library sync via cloud
- GUI native (tetap TUI)
- Android/macOS/Windows port
- Podcast support
- Last.fm scrobbling

### Dependensi
- **ratatui + crossterm** — Terminal UI framework
- **rodio** — Audio playback engine
- **rustfft** — FFT spectrum analysis
- **id3** — Metadata tag parser
- **serde + serde_json** — Cache library & YouTube response
- **yt-dlp** — YouTube search, download, streaming (eksternal)
- **ffmpeg** — Audio conversion (eksternal)
- **mpv / VLC** — Video playback (eksternal)
- **ALSA / PulseAudio** — Linux audio backend (sistem)

### Asumsi
- User sudah punya ~/Music dengan file audio
- User punya koneksi internet untuk fitur YouTube
- User menjalankan di terminal dengan truecolor support
- User sudah install yt-dlp, ffmpeg, dan mpv (opsional)
- Rust toolchain tersedia untuk build

---

## 📄 BAGIAN 7: Aturan Modularitas

Seluruh pengembangan wajib mengikuti prinsip modularitas dengan aturan berikut:

1. **Jangan membuat file yang terlalu besar.**
2. **Targetkan setiap file maksimal sekitar 300–500 baris.**
3. **Jika sebuah file diperkirakan melebihi 500 baris, pecah menjadi beberapa file** berdasarkan tanggung jawab (Single Responsibility Principle).
4. **Setiap modul harus memiliki folder sendiri** yang berisi:
   - **Model** — Struktur data, enum, tipe
   - **Service** — Logika bisnis
   - **Repository** — Akses data / I/O
   - **Controller/API** — Handler / event binding
   - **UI/Component** — Render / widget
   - **Utility** — Fungsi bantu
5. **Hindari fungsi yang terlalu panjang;** usahakan maksimal 30–50 baris.
6. **Jangan menggabungkan banyak fitur yang tidak berkaitan** dalam satu file.
7. **Utamakan keterbacaan, kemudahan pengujian, dan kemudahan pemeliharaan.**
8. **Sebelum menambahkan kode baru, periksa apakah sebaiknya dibuat file baru** daripada memperbesar file yang sudah ada.
9. **Jika sebuah file mulai terlalu besar, lakukan pemecahan secara bertahap** tanpa mengubah perilaku aplikasi.
10. **Pertahankan struktur proyek yang konsisten** dan mudah dipahami oleh AI maupun pengembang.
