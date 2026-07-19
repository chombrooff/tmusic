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

**T-31: Cleanup Dead Code** ✅ Done
- Deskripsi: Hapus fungsi dead: queue.rs `add()`, `add_many()`, playlist.rs `playlist_dir()`, visualizer.rs `is_enabled()`, `num_bars()`. Hapus `#[allow(dead_code)]` yang sudah tidak perlu
- Prioritas: Mid
- File: src/queue.rs, src/playlist.rs, src/visualizer.rs

**T-32: Fix Clippy Warnings** ✅ Done
- Deskripsi: Perbaiki 22 clippy style warnings: manual_clamp, unneeded return, sort_by_key, identical if blocks, stripping suffix, collapsing if, &mut Vec → slice
- Prioritas: Low
- File: Semua src/*.rs

**T-33: FLAC Metadata Support** ✅ Done
- Deskripsi: Tambah parsing ID3/FLAC metadata untuk format FLAC, OGG, WAV, M4A (tidak hanya MP3). Gunakan symphonia atau metaflac crate
- Prioritas: Mid
- File: src/player.rs, src/library.rs

**T-34: Fix Playlist Path** ✅ Done
- Deskripsi: Ubah playlist save path dari `~/.tmusic10_playlists/` ke `~/Music/playlists/` (konsisten dengan README dan YouTube download path)
- Prioritas: Low
- File: src/playlist.rs

**T-35: Shuffle Seed dari Track ID** ✅ Done
- Deskripsi: Gunakan track ID / hash current path sebagai shuffle seed agar konsisten per session, bukan time-based
- Prioritas: Low
- File: src/queue.rs

**T-36: Adaptive FFT Size** ✅ Done
- Deskripsi: Dynamic FFT window size berdasarkan sample rate input (bukan hardcoded 1024)
- Prioritas: Low
- File: src/visualizer.rs

**T-37: Init Git Repository** ✅ Done
- Deskripsi: Init git + .gitignore, commit semua file sebagai initial commit
- Prioritas: Low
- File: (new)

**T-38: Add Unit Tests** ✅ Done
- Deskripsi: Unit test untuk Queue (shuffle, repeat, next/prev), Player state, Visualizer edge cases, Playlist save/load
- Prioritas: Mid
- File: src/queue.rs, src/player.rs, src/visualizer.rs, src/playlist.rs

---

## Modul 7: MPRIS Integration

**T-39: Add D-Bus Dependencies & Skeleton** ✅ Done
- Deskripsi: Tambah crate `zbus 4` dan `zvariant` ke Cargo.toml. Buat modul `mpris.rs` dengan struct `MprisServer` yang implement trait `org.mpris.MediaPlayer2` dan `org.mpris.MediaPlayer2.Player` via zbus
- Prioritas: Mid
- Dependensi: Semua modul sebelumnya
- File: Cargo.toml, src/mpris.rs (new), src/main.rs

**T-40: Wire MPRIS ke App State** ✅ Done
- Deskripsi: Hubungkan MPRIS server dengan App state: sync track info (title, artist, album, length), playback status (Play/Pause/Stop), volume, shuffle/repeat. Handle incoming D-Bus calls (Play, Pause, Next, Previous, Seek, OpenUri, SetPosition)
- Prioritas: Mid
- Dependensi: T-39
- File: src/mpris.rs, src/app.rs, src/main.rs

---

## Modul 8: Inline Cover Art

**T-41: Terminal Cover Art Rendering** ✅ Done
- Deskripsi: Kirim cover art langsung ke terminal via kitty protocol (`\e_Ga...\e\`) atau sixel. Konversi cover (JPEG/PNG) ke format yang didukung terminal. Fallback ke external viewer (Alt+C seperti sekarang) jika terminal tidak support
- Prioritas: Low
- Dependensi: T-38 (cover_art.rs)
- File: src/cover_art.rs, src/ui.rs, Cargo.toml (base64 crate), src/main.rs

---

## Modul 9: Configurable Keybindings

**T-42: Keybinding Struct & Config Schema** ✅ Done
- Deskripsi: Tambah struct `Keybindings` di config.rs dengan field per action (play_pause, next, prev, seek_fwd, seek_bwd, volume_up, volume_down, dll). Default value sama dengan shortcut saat ini. Parse dari config.toml section `[keybindings]`
- Prioritas: Mid
- Dependensi: T-38 (config.rs sudah ada)
- File: src/config.rs

**T-43: Keybinding Lookup Engine** ✅ Done
- Deskripsi: Buat fungsi `resolve_action(key_event) -> Option<Action>` di app.rs yang map key press ke action berdasarkan keybindings yang sedang aktif. Ganti `handle_key()` hardcoded match dengan lookup ke keybindings config
- Prioritas: Mid
- Dependensi: T-42
- File: src/app.rs, src/config.rs

**T-44: Rebind UI & Validasi** ✅ Done
- Deskripsi: Tambah mode rebind di UI (tekan tombol untuk assign shortcut), validasi bentrok keybinding, tampilkan current binding di Help page
- Prioritas: Low
- Dependensi: T-43
- File: src/app.rs, src/ui.rs

---

## Modul 10: Equalizer

**T-45: Biquad Filter Pipeline** ✅ Done
- Deskripsi: Tambah crate `biquad` atau implementasi manual biquad filter. Buat struct `Equalizer` di `equalizer.rs` dengan 10 band (32Hz, 64Hz, 125Hz, 250Hz, 500Hz, 1kHz, 2kHz, 4kHz, 8kHz, 16kHz). Setiap band punya gain -12dB s/d +12dB. Process samples via cascade filter chain
- Prioritas: Low
- Dependensi: T-38 (player.rs sample capture)
- File: Cargo.toml, src/equalizer.rs (new)

**T-46: Equalizer UI & Config** ✅ Done
- Deskripsi: Tampilkan EQ graph di UI (gain per band sebagai horizontal bar). Simpan preset EQ ke config.toml. Keyboard shortcut untuk toggle EQ page. Reset EQ ke flat
- Prioritas: Low
- Dependensi: T-45
- File: src/equalizer.rs, src/config.rs, src/ui.rs, src/app.rs

---

## Modul 11: Crossfade

**T-47: Overlap Playback Engine** ✅ Done
- Deskripsi: Buat mekanisme crossfade di player.rs. Ketika track mendekati akhir (threshold configurable, default 3s), mulai decode track berikutnya di sink kedua. Crossfade duration (default 3s) — volume fade-out track lama + fade-in track baru linear
- Prioritas: Low
- Dependensi: T-01, T-20
- File: src/player.rs

**T-48: Crossfade Config & UI Indicator** ✅ Done
- Deskripsi: Tambah field `crossfade_duration` (detik) ke config.toml. Tampilkan indikator crossfade di Now Playing panel saat transisi aktif
- Prioritas: Low
- Dependensi: T-47
- File: src/config.rs, src/ui.rs

---

## Modul 12: Lyrics Display

**T-49: LRC Parser** ✅ Done
- Deskripsi: Buat modul `lyrics.rs`. Parse file `.lrc` (format: `[mm:ss.xx] lyric text`). Handle extended format (ti, ar, al, by, offset). Cari file LRC berdasarkan nama file audio (path/file.lrc). Simpan parsed lines dalam Vec dengan timestamp
- Prioritas: Low
- File: src/lyrics.rs (new)

**T-50: Syncronized Lyrics UI** ✅ Done
- Deskripsi: Tampilkan lyrics di Now Playing panel, auto-scroll ke line yang sesuai dengan elapsed time. Highlight line aktif. Fallback "No lyrics available" jika file LRC tidak ditemukan
- Prioritas: Low
- Dependensi: T-49
- File: src/lyrics.rs, src/ui.rs, src/app.rs

---

## Modul 13: Pipewire Support

**T-51: Pipewire Audio Backend** ❌ Cancelled
- Deskripsi: Tidak diimplementasi — rodio via ALSA sudah kompatibel dengan Pipewire (melalui pipewire-pulse/pipewire-alsa). Implementasi explicit pipewire crate terlalu kompleks (+30 deps) tanpa benefit signifikan
- Prioritas: Low
- File: N/A

---

## Modul 14: Modularitas — Refactor `player.rs` → `player/`

**T-52: Buat Folder `player/` dengan Struktur Modul** ✅ Done
- Deskripsi: Buat folder `src/player/` dengan `mod.rs`, `model.rs`, `service.rs`, `decoder.rs`, `crossfade.rs`. Pindahkan kode dari `player.rs` (607 LOC) ke file-file tersebut. `mod.rs` re-export public API. Tidak mengubah perilaku aplikasi
- Prioritas: High
- Dependensi: Semua modul sebelumnya
- File: src/player.rs → src/player/mod.rs, src/player/model.rs, src/player/service.rs, src/player/decoder.rs, src/player/crossfade.rs

**T-53: Model Layer — `player/model.rs`** ✅ Done
- Deskripsi: Pindah dan pisahkan semua struct/enum terkait state playback: `PlayerState`, `PlaybackStatus`, `CrossfadeState` (jika ada), konstanta (DEFAULT_VOLUME, SEEK_STEP). Maks 150 baris
- Prioritas: High
- Dependensi: T-52
- File: src/player/model.rs

**T-54: Service Layer — `player/service.rs`** ✅ Done
- Deskripsi: Pindah fungsi layanan audio: `play()`, `pause()`, `stop()`, `seek()`, `set_volume()`, `get_elapsed()`, `get_duration()`, `is_playing()`, `get_audio_samples()`. Setiap fungsi maks 50 baris
- Prioritas: High
- Dependensi: T-52, T-53
- File: src/player/service.rs

**T-55: Decoder Layer — `player/decoder.rs`** ✅ Done
- Deskripsi: Pindah logika decoding file dan parsing ID3/FLAC metadata: `load_file()`, `parse_id3()`, `parse_flac()`, `get_format()`. Pisahkan dari logika playback
- Prioritas: High
- Dependensi: T-52
- File: src/player/decoder.rs

**T-56: Crossfade — `player/crossfade.rs`** ✅ Done
- Deskripsi: Pindah logika dual-sink crossfade: `tick_crossfade()`, `finish_crossfade()`, fade curve (linear). Isolasi dari service utama agar mudah di-test
- Prioritas: Mid
- Dependensi: T-52
- File: src/player/crossfade.rs

---

## Modul 15: Modularitas — Refactor `app.rs` → `app/`

**T-57: Buat Folder `app/` dengan Struktur Modul** ✅ Done
- Deskripsi: Buat folder `src/app/` dengan `mod.rs`, `model.rs`, `service.rs`, `controller.rs`, `mpris_handler.rs`, `eq_handler.rs`. Pindahkan kode dari `app.rs` (1,062 LOC → file terbesar). `mod.rs` re-export public API
- Prioritas: High
- Dependensi: T-52 s.d. T-56
- File: src/app.rs → src/app/mod.rs, src/app/model.rs, src/app/service.rs, src/app/controller.rs, src/app/mpris_handler.rs, src/app/eq_handler.rs

**T-58: Model Layer — `app/model.rs`** ✅ Done
- Deskripsi: Pindah struct/enum state aplikasi: `App`, `Page` (Playlist/Browser/YouTube/Help/Eq), `AppMode`, `EqState`, `MprisCommand`, `Action`, `Notification`. Maks 200 baris
- Prioritas: High
- Dependensi: T-57
- File: src/app/model.rs

**T-59: Service Layer — `app/service.rs`** ✅ Done
- Deskripsi: Pindah logika bisnis: `play_song()`, `next_song()`, `previous_song()`, `add_to_queue()`, `remove_from_queue()`, `save_playlist()`, `load_playlist()`, `scan_library()`, `cycle_theme()`, `cycle_visualizer()`. Setiap fungsi maks 50 baris
- Prioritas: High
- Dependensi: T-57, T-58
- File: src/app/service.rs

**T-60: Navigation — `app/navigation.rs`** ✅ Done
- Deskripsi: Pindah event handling: `handle_key()`, `handle_mouse()`, `process_event()`. Input dari crossterm di-map ke Action via keybinding lookup. Pisahkan per page (match Page → handler masing-masing)
- Prioritas: High
- Dependensi: T-57, T-58, T-59
- File: src/app/controller.rs

**T-61: Equalizer Handler — `app/eq_handler.rs`** ✅ Done
- Deskripsi: Pindah logika EQ page: `eq_adjust_gain()`, `eq_toggle_enabled()`, `eq_reset()`, `eq_select_band()`. Isolasi agar terpisah dari main controller
- Prioritas: Mid
- Dependensi: T-57
- File: src/app/eq_handler.rs

**T-62: MPRIS Handler — `app/mpris_handler.rs`** ✅ Done
- Deskripsi: Pindah logika MPRIS command processing: `process_mpris_command()`, `sync_mpris_state()`. Isolasi dari service utama
- Prioritas: Mid
- Dependensi: T-57
- File: src/app/mpris_handler.rs

**T-63: Lyrics Integration — `app/lyrics_handler.rs`** ✅ Done
- Deskripsi: Pindah logika loading dan update lyrics: `load_lyrics()`, `update_lyrics()`. Pisahkan dari service utama
- Prioritas: Low
- Dependensi: T-57
- File: src/app/lyrics_handler.rs

---

## Modul 16: Modularitas — Refactor `ui.rs` → `ui/`

**T-64: Buat Folder `ui/` dengan Struktur Modul** 🔲 Todo
- Deskripsi: Buat folder `src/ui/` dengan `mod.rs`, `now_playing.rs`, `playlist_page.rs`, `browser_page.rs`, `youtube_page.rs`, `help_page.rs`, `eq_page.rs`, `components.rs`. Pindahkan kode dari `ui.rs` (1,151 LOC). `mod.rs` berisi `draw()` utama yang dispatch ke masing-masing page renderer
- Prioritas: High
- Dependensi: T-57 s.d. T-63
- File: src/ui.rs → src/ui/mod.rs, src/ui/now_playing.rs, src/ui/playlist_page.rs, src/ui/browser_page.rs, src/ui/youtube_page.rs, src/ui/help_page.rs, src/ui/eq_page.rs, src/ui/components.rs

**T-65: Now Playing Panel — `ui/now_playing.rs`** 🔲 Todo
- Deskripsi: Pindah render Now Playing panel: cover art, metadata (title/artist/album), progress bar + elapsed/total time, status icons (shuffle/repeat/visualizer/EQ), lyrics sync display. Maks 200 baris
- Prioritas: High
- Dependensi: T-64
- File: src/ui/now_playing.rs

**T-66: Playlist Page — `ui/playlist_page.rs`** 🔲 Todo
- Deskripsi: Pindah render halaman Playlist: queue list with highlight current track, scroll indicator, header kolom
- Prioritas: High
- Dependensi: T-64
- File: src/ui/playlist_page.rs

**T-67: Browser Page — `ui/browser_page.rs`** 🔲 Todo
- Deskripsi: Pindah render halaman Browser: tree folder view, scrollable, expand/collapse indicators
- Prioritas: High
- Dependensi: T-64
- File: src/ui/browser_page.rs

**T-68: YouTube Page — `ui/youtube_page.rs`** 🔲 Todo
- Deskripsi: Pindah render halaman YouTube: search input, result list, action hints (Enter/D/V)
- Prioritas: High
- Dependensi: T-64
- File: src/ui/youtube_page.rs

**T-69: Help Page — `ui/help_page.rs`** 🔲 Todo
- Deskripsi: Pindah render halaman Help: tabel shortcut berdasarkan keybindings aktif (bukan hardcoded)
- Prioritas: Mid
- Dependensi: T-64
- File: src/ui/help_page.rs

**T-70: EQ Page — `ui/eq_page.rs`** 🔲 Todo
- Deskripsi: Pindah render halaman Equalizer: 10 band gain sliders, enable/disable toggle, frequency labels, nilai gain per band
- Prioritas: Mid
- Dependensi: T-64
- File: src/ui/eq_page.rs

**T-71: Shared Components — `ui/components.rs`** 🔲 Todo
- Deskripsi: Pindah widget reusabledari ui.rs: progress bar, tab bar, scrollbar, notification popup, header/footer. Setiap widget fungsi render mandiri, maks 50 baris
- Prioritas: Mid
- Dependensi: T-64
- File: src/ui/components.rs

**T-72: Modularitas — Refactor `visualizer.rs` + `ui_visualizer.rs`** ✅ Done
- Deskripsi: Gabung `visualizer.rs` (FFT logic) + `ui_visualizer.rs` (rendering) ke folder `src/visualizer/` dengan `mod.rs`, `fft.rs` (analisis), `render.rs` (7 mode rendering). Masing-masing file maks 300 baris
- Prioritas: Mid
- Dependensi: T-64
- File: src/visualizer.rs → src/visualizer/mod.rs, src/visualizer/fft.rs, src/visualizer/render.rs

---

## Modul 17: Modularitas — Refactor Modul Kecil

**T-73: Modularitas — Refactor `config.rs` → `config/`** ✅ Done
- Deskripsi: Buat folder `src/config/` dengan `mod.rs`, `model.rs` (struct Config + sub-configs), `parser.rs` (keybinding parse, load/save). Pisahkan model dari logika parsing
- Prioritas: Mid
- Dependensi: Semua modul sebelumnya
- File: src/config.rs → src/config/mod.rs, src/config/model.rs, src/config/parser.rs

**T-74: Modularitas — Refactor `youtube.rs` → `youtube/`** ✅ Done
- Deskripsi: Buat folder `src/youtube/` dengan `mod.rs`, `service.rs` (search, play, download), `model.rs` (SearchResult, VideoInfo). Pisahkan model dari logika subprocess
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/youtube.rs → src/youtube/mod.rs, src/youtube/model.rs, src/youtube/service.rs

**T-75: Modularitas — Refactor `library.rs` → `library/`** ✅ Done
- Deskripsi: Buat folder `src/library/` dengan `mod.rs`, `service.rs` (scan, cache), `model.rs` (CachedLibrary, ScanProgress)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/library.rs → src/library/mod.rs, src/library/model.rs, src/library/service.rs

**T-76: Modularitas — Refactor `queue.rs` → `queue/`** ✅ Done
- Deskripsi: Buat folder `src/queue/` dengan `mod.rs`, `service.rs` (add, remove, shuffle, repeat, next/prev), `model.rs` (Queue, RepeatMode, ShuffleMode)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/queue.rs → src/queue/mod.rs, src/queue/model.rs, src/queue/service.rs

**T-77: Modularitas — Refactor `playlist.rs` → `playlist/`** ✅ Done
- Deskripsi: Buat folder `src/playlist/` dengan `mod.rs`, `service.rs` (save, load, list), `model.rs` (Playlist, M3uEntry)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/playlist.rs → src/playlist/mod.rs, src/playlist/model.rs, src/playlist/service.rs

**T-78: Modularitas — Refactor `browser.rs` → `browser/`** ✅ Done
- Deskripsi: Buat folder `src/browser/` dengan `mod.rs`, `service.rs` (scan, navigate), `model.rs` (DirEntry, BrowserState)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/browser.rs → src/browser/mod.rs, src/browser/model.rs, src/browser/service.rs

**T-79: Modularitas — Refactor `theme.rs` → `theme/`** ✅ Done
- Deskripsi: Buat folder `src/theme/` dengan `mod.rs`, `model.rs` (Theme enum, ThemeColors struct), `service.rs` (apply, cycle, lookup)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/theme.rs → src/theme/mod.rs, src/theme/model.rs, src/theme/service.rs

**T-80: Modularitas — Refactor `cover_art.rs` → `cover_art/`** ✅ Done
- Deskripsi: Buat folder `src/cover_art/` dengan `mod.rs`, `extractor.rs` (ID3/FLAC parsing), `renderer.rs` (kitty protocol, base64)
- Prioritas: Low
- Dependensi: Semua modul sebelumnya
- File: src/cover_art.rs → src/cover_art/mod.rs, src/cover_art/extractor.rs, src/cover_art/renderer.rs

---

## Modul 18: Finalisasi & Dokumentasi

**T-81: Update `main.rs` — Path Imports** ✅ Done
- Deskripsi: Update semua `mod` dan `use` di `main.rs` dan `lib.rs` (jika ada) untuk mencerminkan struktur folder baru. Pastikan kompilasi tidak broken
- Prioritas: High
- Dependensi: T-52 s.d. T-80
- File: src/main.rs

**T-82: Verifikasi — `cargo test` & `cargo clippy`** ✅ Done
- Deskripsi: Jalankan `cargo test` (63 tests harus pass) dan `cargo clippy` (0 error, 0 warning). Perbaiki jika ada yang broken karena refactor
- Prioritas: High
- Dependensi: T-81
- File: Semua

**T-83: Update `.agents/4-LEGACY-DECODER.md`** ✅ Done
- Deskripsi: Update dokumentasi struktur folder baru (17 file → ~30+ file dalam folder). Update LOC per modul, dependency graph
- Prioritas: Low
- Dependensi: T-82
- File: .agents/4-LEGACY-DECODER.md

**T-84: Update `install.sh` & `README.md`** ✅ Done
- Deskripsi: Pastikan install script dan README tetap akurat setelah refactor. Update struktur folder di README jika ada
- Prioritas: Low
- Dependensi: T-82
- File: install.sh, README.md
