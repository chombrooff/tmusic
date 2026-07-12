# Legacy Decoder: TMusic10

## Ringkasan

| Item | Detail |
|------|--------|
| Bahasa | Rust (edition 2021) |
| Total LOC | 4.588 (11 files) |
| Dependensi | 10 crate |
| Tipe | Terminal Music Player (TUI) |
| Platform | Linux (ALSA/PulseAudio) |
| Status Build | ✅ Clean compile (0 error, 22 clippy warnings) |

---

## Arsitektur

### Dependency Graph
```
main.rs (entry point)
  ├── app.rs (state machine, orchestrator)
  │     ├── player.rs → rodio (audio engine)
  │     ├── queue.rs (Vec-based queue + shuffle)
  │     ├── browser.rs (tree folder browser)
  │     ├── library.rs (JSON cache + scanner)
  │     ├── playlist.rs (.m3u persistence)
  │     ├── visualizer.rs → rustfft (FFT)
  │     ├── youtube.rs → yt-dlp (subprocess)
  │     └── theme.rs (5 color themes)
  └── ui.rs (ratatui rendering)
```

### Alur Event Loop
```
crossterm poll(50ms)
  → Event::Key → app.handle_key() → action → ui::draw()
  → Event::Mouse → app.handle_mouse() → seek/volume → ui::draw()
  → tick() → player.tick() + visualizer.update() + library.poll() + auto_next()
```

### Module Size
| File | Lines | Function |
|------|-------|----------|
| ui.rs | 1.343 | TUI rendering (terbesar) |
| app.rs | 817 | State machine & actions |
| visualizer.rs | 391 | FFT + 7 modes |
| library.rs | 384 | Library scanner + JSON cache |
| player.rs | 324 | Audio engine |
| youtube.rs | 283 | YouTube integration |
| queue.rs | 272 | Queue management |
| main.rs | 252 | Entry point + event loop |
| browser.rs | 228 | Folder tree |
| theme.rs | 160 | 5 themes |
| playlist.rs | 134 | .m3u save/load |

---

## Code Quality Analysis

### ✅ Strengths
1. **Arsitektur bersih** — Module separation of concerns, player/queue/visualizer independent
2. **Error handling** — anyhow + context untuk error messages
3. **Thread safety** — Arc<Mutex> untuk sample ring buffer + YouTube download shared state
4. **Audio capture** — SampleSource interceptor pattern (dekorator) elegan
5. **YouTube fallback** — Trait-based backend dengan UnavailableBackend graceful degradation
6. **FFT visualizer** — Logarithmic bin mapping, peak hold/decay, temporal smoothing
7. **Library polling** — Background changed-file detection tanpa blocking
8. **Mouse support** — Click-to-seek dengan coordinate mapping

### ⚠️ Issues (Clippy Warnings)
22 clippy warnings — semua **style**, zero error:
- `manual_clamp` (1) — clamp pattern tanpa fungsi clamp
- `needless_range_loop` (1) — loop pakai indeks manual
- `sort_by_key` (3) — bisa pakai `.sort_by_key()` daripada `.sort_by(|a,b| ...)`
- identical `if` blocks (4) — duplikasi logika
- `unneeded return` (6) — return di akhir fungsi tidak perlu
- `push` immediately after creation (1) — bisa pakai vec![]
- `stripping suffix manually` (2) — strip extension manual daripada `strip_suffix`
- `&mut Vec` instead of `&mut [_]` (1) — bisa pakai slice reference
- `if` statement can be collapsed (3) — kondisi bertingkat bisa disederhanakan

### 🗑️ Dead Code
7 fungsi marked `#[allow(dead_code)]`:

| File | Fungsi | Status |
|------|--------|--------|
| queue.rs:57 | `add()` | ✅ Truly unused — dipanggil `add_many()` tapi itu juga dead |
| queue.rs:77 | `add_many()` | ✅ Truly unused — ganti oleh `add_many_with_duration()` |
| playlist.rs:45 | `load()` | ⚠️ Digunakan di app.rs? Check — YA, dipanggil |
| playlist.rs:96 | `list_playlists()` | ⚠️ Digunakan di app.rs — false positive annotation |
| playlist.rs:116 | `delete()` | ⚠️ Digunakan di app.rs — false positive annotation |
| playlist.rs:131 | `playlist_dir()` | ✅ Truly unused — getter tidak pernah dipanggil |
| visualizer.rs:350 | `is_enabled()` | ✅ Truly unused |
| visualizer.rs:356 | `num_bars()` | ✅ Truly unused |

### 🔒 Security Review
- **Shell injection:** ✅ Tidak ada — semua argumen via `Command::new().args()` bukan shell string
- **Path traversal:** ✅ Aman — browser.rs path dari filesystem, bukan user input
- **Input sanitasi:** ⚠️ Input binding langsung ke yt-dlp arg — tapi args array otomatis escape
- **URL handling:** ⚠️ URL dari search results dipakai langsung — risiko SSRF minimal (yt-dlp handle)
- **Unsafe code:** ✅ Tidak ada `unsafe` di kode aplikasi

### 📊 Complex Functions (High Cyclomatic Complexity)
1. `app.rs:yt_submit_input()` — 60+ lines, nested match, branch kompleks
2. `ui.rs:render_bars_visualizer()` — 90 lines, nested loop + conditional rendering
3. `visualizer.rs:update()` — 120 lines, multi-mode FFT processing
4. `app.rs:tick()` — Audio capture + visualizer + library poll + auto-next

### 🔄 Technical Debt
| Item | Impact | Saran |
|------|--------|-------|
| ID3 hanya untuk MP3 | FLAC metadata tidak dibaca | Migrasi ke symphonia untuk semua format |
| LCG shuffle seed based time | Reproducibility rendah | Seed dari current track ID |
| Playlist save path ~/.tmusic10_playlists/ | Tidak intuitif | Pindah ke ~/Music/playlists/ |
| `strip_ext()` manual | Rapuh | Pakai `Path::file_stem()` |
| Visualizer fft_size hardcoded 1024 | Tidak adaptif | Dynamic FFT size berdasarkan sample rate |
| `#[allow(dead_code)]` leftovers | Kebisingan kode | Cleanup annotation yang tidak perlu |

---

## Business Rules (dari Code)

1. Queue: Add dengan duration — shuffle insert random position, non-shuffle append
2. Repeat Off: Stop setelah queue habis
3. Repeat All: Wrap around (modulo)
4. Repeat One: Loop current track
5. Shuffle: LCG permutation, current track tetap di play_pos 0
6. Volume: Range 0.0–2.0 (0-200%), default 1.0
7. Visualizer: Peak hold 8 ticks, decay 0.01, gravity 0.002, rise speed 0.30
8. YouTube: Auto-clean /tmp/tmusic10-youtube/ setelah playback
9. Library: Cache JSON di ~/.tmusic10_playlists/library.json
10. Themes: Session-only, reset ke Default saat restart

---

## Rekomendasi

1. **Cleanup dead code** — Hapus `add()`, `add_many()`, `playlist_dir()`, `is_enabled()`, `num_bars()`
2. **Fix clippy warnings** — 22 style issues, 11 auto-fixable dengan git init
3. **FLAC metadata** — Tambah dukungan `metaflac` atau migrate ke `symphonia` untuk metadata semua format
4. **Playlist path** — Ubah dari `~/.tmusic10_playlists/` ke `~/Music/playlists/` (konsisten dengan README)
5. **FFT adaptive size** — Dynamic FFT window berdasarkan sample rate input
6. **Add test suite** — Unit test untuk queue logic (shuffle, repeat), visualizer edge cases
7. **Pipewire support** — rodio sudah support via ALSA compatibility, tapi bisa explicit Pipewire backend
