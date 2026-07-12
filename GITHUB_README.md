# 📤 Panduan Upload ke GitHub

Panduan langkah demi langkah untuk mengupload project **TMusic10 With MPV** ke GitHub.

---

## 1. Buat Akun GitHub

Kunjungi [https://github.com](https://github.com) dan daftar (gratis).

---

## 2. Buat Repository Baru

- Klik tombol **+** (pojok kanan atas) → **New repository**
- Isi **Repository name**: `tmusic10`
- Biarkan **Public**
- **Jangan centang** "Initialize this repository with a README" (sudah ada)
- Klik **Create repository**

---

## 3. Upload Kode ke GitHub

Buka terminal, lalu jalankan perintah berikut **(ganti `NAMA_AKUN_ANDA` dengan username GitHub Anda)**:

```bash
# Masuk ke folder Projects
cd /home/bp2rd/Projects

# Buat folder dengan nama tmusic10 (copy semua file)
cp -r "Tmusic10 With MPV LINUX" tmusic10

# Masuk ke folder baru
cd tmusic10

# Buat file .gitignore (biar folder target/ tidak ikut)
echo "target/" > .gitignore

# Inisialisasi Git
git init

# Tambahkan semua file
git add .

# Commit pertama
git commit -m "Initial commit"

# Rename branch ke main
git branch -M main

# Hubungkan ke repository GitHub
git remote add origin https://github.com/NAMA_AKUN_ANDA/tmusic10.git

# Upload ke GitHub
git push -u origin main
```

> **⚠️ PENTING**: Ganti `NAMA_AKUN_ANDA` dengan username GitHub Anda yang asli.

---

## 4. Verifikasi

Buka halaman repository GitHub Anda:
```
https://github.com/NAMA_AKUN_ANDA/tmusic10
```

Semua file akan terlihat di sana.

---

## 5. Cara Clone & Install (untuk pengguna lain)

```bash
git clone https://github.com/NAMA_AKUN_ANDA/tmusic10.git
cd tmusic10
chmod +x install.sh
./install.sh
```

Atau install manual:
```bash
cd tmusic10
cargo install --path .
```

---

## 6. Update Kode ke GitHub (jika ada perubahan)

```bash
cd /home/bp2rd/Projects/tmusic10

# Lihat perubahan
git status
git diff

# Stage dan commit
git add .
git commit -m "Pesan perubahan"

# Upload
git push
```

---

## 📁 Catatan

- Folder `target/` (hasil build Rust) otomatis diabaikan oleh `.gitignore`
- File data pengguna (`~/.tmusic10_playlists/`) tidak ikut terupload — hanya kode project
- `~/Music` dan file download YouTube tidak terpengaruh
