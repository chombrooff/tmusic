# AUDIT PERTAMA — TMusic10 With MPV LINUX

> Hasil audit kode sumber TMusic10 v1.0.0 — temuan keamanan, bug, kualitas kode, & rekomendasi perbaikan.

**Tanggal:** 5 Juli 2026  
**Pengaudit:** AI Code Review  
**Skor:** 8/10 — Kode solid, beberapa isu minor yang perlu dibenahi.

---

## Ringkasan Temuan

| Kategori | Jumlah |
|----------|-------:|
| 🔴 Security | 1 |
| 🟡 Potensi Bug | 5 |
| 🟢 Code Quality | 5 |
| ⚡ Performance | 1 |

---

## 🔴 Security

| # | Berkas | Baris | Severitas | Temuan |
|---|--------|------:|-----------|--------|
| 1 | `main.rs` | 54–57 | **Medium** | Stderr di-redirect ke `/dev/null` via `libc::dup2` untuk menekan peringatan ALSA. Efek samping: **semua** error stderr (panic, rodio, yt-dlp, dll) ikut lenyap. Debugging jadi sangat sulit, error real tidak terlihat. |

**Rekomendasi:**
- Ganti dengan selective filter (hanya suppress pesan yang mengandung "ALSA" / "underrun")
- Atau tambah CLI flag `--quiet` / `--suppress-alsa` untuk mengaktifkan redirect
- Atau arahkan stderr ke file log (`~/.tmusic10/error.log`) alih-alih `/dev/null`

---

## 🟡 Potensi Bug

| # | Berkas | Baris | Severitas | Temuan |
|---|--------|------:|-----------|--------|
| 2 | `app.rs` | 805–815 | Low | `truncate_str()` memotong based on `char`, bukan grapheme cluster. Emoji/multi-byte Unicode (🔀, ▶, dll) bisa terpotong di tengah dan tampil rusak. |
| 3 | `youtube.rs` | 85 | Low | Query YouTube (`ytsearch10:{query}`) tidak di-URL-encode. Karakter khusus seperti `&`, `#`, `%` bisa mengubah perilaku pencarian atau menyebabkan error. |
| 4 | `app.rs` | 634, 723, 753 | **Medium** | Setiap download YouTube bikin `thread::spawn()` baru tanpa batas. Jika pengguna melakukan banyak download berurutan, resource thread bisa habis. Tidak ada thread pool atau task queue. |
| 5 | `queue.rs` | 90–92 | Low | `reshuffle()` dipanggil di dalam loop `add_many_with_duration()` (per entri) dan sekali lagi di luar → O(n²) untuk n entri. Untuk 1000+ lag, ini terasa. |
| 6 | `player.rs` | 224–232 | Low | `seek_to()` set `play_started = Instant::now()` dan `pause_elapsed = pos`. Jika seek dilakukan saat paused, kalkulasi elapsed jadi tidak akurat. |

**Rekomendasi:**
- Gunakan [unicode-width](https://crates.io/crates/unicode-width) crate untuk truncation yang aman
- Tambah dependency `percent-encoding` atau gunakan `url` crate untuk encode query
- Ganti `thread::spawn` dengan channel-based task queue atau thread pool (crate `threadpool`)
- Pindahkan `reshuffle()` keluar dari loop atau gunakan incremental shuffle
- Bedakan state seek saat playing vs paused

---

## 🟢 Code Quality

| # | Berkas | Baris | Severitas | Temuan |
|---|--------|------:|-----------|--------|
| 7 | `ui.rs` & `library.rs` | 1317, 377 | Low | Fungsi `strip_ext()` di-*duplicate* di dua file. Melanggar DRY. |
| 8 | `visualizer.rs` | 95 | Low | `FftPlanner` dibuat ulang setiap kali mode visualizer berganti (`Visualizer::new()`). Planner ini mahal komputasinya (mencari algoritma FFT optimal). |
| 9 | `player.rs` | 290–310 | Info | Parsing metadata ID3 hanya untuk MP3. FLAC/WAV/OGG/M4A tidak dapat metadata artist/album. |
| 10 | `queue.rs` | 56 | Info | `Queue::add()` ditandai `#[allow(dead_code)]` karena tidak dipakai — semua panggilan via `add_with_duration()`. Bisa dihapus. |
| 11 | `app.rs` | 389–393 | Info | Visualizer di-reinit tiap cycle: `self.visualizer = Visualizer::new(next)`. Sensitivity dipertahankan, tapi state bar_states (peak/decay) di-reset. |

**Rekomendasi:**
- Ekstrak `strip_ext()` ke utility module bersama (`src/util.rs`)
- Simpan `Arc<dyn Fft>` di Visualizer dan ganti hanya jika `fft_size` berubah
- Tambah parsing metadata FLAC via crate `metaflac` (FLAC native) atau `id3` (FLAC juga support ID3)
- Hapus method `Queue::add()` yang tidak terpakai
- Jangan re-init seluruh Visualizer saat ganti mode — cukup ganti field `mode` saja, pertahankan bar_states

---

## ⚡ Performance

| # | Berkas | Baris | Severitas | Temuan |
|---|--------|------:|-----------|--------|
| 12 | `ui.rs` | 410–497 | Low | `render_bars_visualizer()` membuat 1 widget `Paragraph` per baris terminal (bisa 50–100 widget per frame). ratatui mendukung rendering langsung ke buffer — pendekatan saat ini boros resource CPU. |

**Rekomendasi:**
- Render seluruh visualizer dalam 1 `Paragraph`/`Buffer` alih-alih 1 widget per baris
- Atau gunakan `Canvas` / custom widget dari ratatui

---

## Daftar Perbaikan Prioritas

| Prioritas | # | Temuan | Estimasi |
|-----------|---|--------|----------|
| 🔴 **P1** | 1 | Hapus/ubah stderr redirect ke `/dev/null` | 15 menit |
| 🟡 **P2** | 4 | Ganti thread spawning dengan task queue | 30 menit |
| 🟡 **P3** | 3 | URL-encode query YouTube | 10 menit |
| 🟡 **P4** | 2 | Perbaiki `truncate_str()` untuk Unicode | 15 menit |
| 🟢 **P5** | 8 | Cache FFT planner di Visualizer | 20 menit |
| 🟢 **P6** | 7 | Ekstrak `strip_ext()` ke utility | 10 menit |
| 🟢 **P7** | 5 | Optimasi shuffle O(n²) | 15 menit |
| 🟢 **P8** | 12 | Optimasi rendering visualizer | 45 menit |
| 🔵 **P9** | 6 | Perbaiki seek saat paused | 10 menit |
| 🔵 **P10** | 11 | Jangan re-init visualizer tiap ganti mode | 15 menit |
| 🔵 **P11** | 9 | Tambah parsing metadata FLAC | 20 menit |
| 🔵 **P12** | 10 | Hapus method tidak terpakai | 5 menit |

---

## Yang Bisa Ditambahkan (Dari STATUS.md)

Dari file `STATUS.md` bagian "Yang Perlu/Mungkin Ditambahkan", berikut relevansinya dengan hasil audit:

| Fitur | Relevansi dengan Audit |
|-------|------------------------|
| Dukungan Spotify / streaming lain | Tidak terkait — ide fitur baru |
| Equalizer audio | Tidak terkait — ide fitur baru |
| Dukungan keyboard multimedia | Tidak terkait — ide fitur baru |
| Sinkronisasi lintas perangkat | Tidak terkait — ide fitur baru |
| GUI desktop | Tidak terkait — ide fitur baru |
| Dukungan Windows/macOS | Tidak terkait — ide fitur baru |

> Tidak ada item dari STATUS.md yang overlap dengan temuan audit. Semua temuan audit adalah perbaikan teknis (technical debt), bukan fitur baru.

---

## 🔴 PIN: Keterbatasan Adaptasi yt-dlp

**Status:** Belum ditangani — perlu dikerjakan di masa depan.

Yang sudah dilakukan:
- **Runtime detection** di `detect_backend()` (`youtube.rs`) — test format JSON yt-dlp saat startup, jika berubah fallback ke mode tidak tersedia
- **Graceful fallback** — UI menampilkan peringatan, fitur YouTube nonaktif, fitur lain tetap jalan

Yang **belum** dilakukan (masih perlu):
- Aplikasi tidak bisa otomatis menyesuaikan parsing jika format output JSON yt-dlp berubah
- Tidak ada strategi parsing multi-versi

**Solusi potensial ke depan:**
1. **Versi pinning** — bundle yt-dlp versi tertentu dengan aplikasi (via container/flatpak/submodule)
2. **Parsing multi-versi** — coba beberapa format/struktur JSON berbeda hingga salah satu cocok
3. **Ekstrak parser ke file terpisah** — agar mudah di-update tanpa sentuh seluruh kode

---

## 🔴 PIN: Whisper STT + Ollama Translate

**Prioritas:** Rendah  
**Status:** 🔴 Belum dimulai — ide fitur, perlu arsitektur baru

Tambahkan fitur transkripsi audio (film, podcast, lagu, YouTube) via Whisper lokal, lalu translate/summarize via Ollama (Qwen/Llama).

### Dukungan Arsitektur Saat Ini
- **YouTubeBackend trait** — pola bisa dipakai untuk WhisperBackend / TranslateBackend
- **Thread spawning** — bisa复用 untuk transkripsi berat
- **detect_backend() pattern** — bisa deteksi whisper.cpp + ollama

### Saran Model
| Kebutuhan | Rekomendasi |
|-----------|-------------|
| STT | `whisper.cpp` / `faster-whisper` (CPU/GPU) |
| Translate EN→ID | Qwen 2.5 7B via Ollama |
| Lirik lagu | Whisper + Qwen |
| Summarize podcast | Qwen 2.5 / Llama 3.2 via Ollama |

### Kendala
1. Whisper via subprocess (spt yt-dlp) atau `whisper-rs` crate
2. GPU/CPU berat — thread terpisah
3. Ollama harus `ollama serve` — detection startup

**Status:** Belum ditangani — perlu dikerjakan di masa depan.

Yang sudah dilakukan:
- **Runtime detection** di `detect_backend()` (`youtube.rs`) — test format JSON yt-dlp saat startup, jika berubah fallback ke mode tidak tersedia
- **Graceful fallback** — UI menampilkan peringatan, fitur YouTube nonaktif, fitur lain tetap jalan

Yang **belum** dilakukan (masih perlu):
- Aplikasi tidak bisa otomatis menyesuaikan parsing jika format output JSON yt-dlp berubah
- Tidak ada strategi parsing multi-versi

**Solusi potensial ke depan:**
1. **Versi pinning** — bundle yt-dlp versi tertentu dengan aplikasi (via container/flatpak/submodule)
2. **Parsing multi-versi** — coba beberapa format/struktur JSON berbeda hingga salah satu cocok
3. **Ekstrak parser ke file terpisah** — agar mudah di-update tanpa sentuh seluruh kode

---

## Catatan Tambahan

- Secara keseluruhan arsitektur aplikasi baik: pemisahan modul jelas (`app`, `player`, `queue`, `ui`, dll)
- Error handling via `anyhow` sudah memadai
- Semua state aplikasi terpusat di `App` struct — mudah dilacak
- Penggunaan `Arc<Mutex<>>` untuk jembatan sample audio ke visualizer sudah tepat
- YouTube integration via subprocess cukup rapi
- Potensi besar untuk dikembangkan lebih lanjut dengan basis kode yang sudah solid

---

Jika ingin implementasi perbaikan di atas, cukup beri tahu saya dan saya akan mengerjakan berdasarkan prioritas di atas.
