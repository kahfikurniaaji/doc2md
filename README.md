# doc2md

Bahasa Indonesia · [English](README.en.md)

CLI Rust untuk mengonversi PDF dan Microsoft Word menjadi Markdown di Linux atau WSL. Konversi berlangsung lokal; dokumen tidak diunggah ke layanan eksternal.

## Instalasi

Siapkan Rust dan Cargo. Di Ubuntu atau WSL, instal dependensi konversi:

```bash
sudo apt install pandoc poppler-utils antiword
```

Lalu instal CLI dari source:

```bash
git clone https://github.com/kahfikurniaaji/doc2md.git
cd doc2md
cargo install --locked --path .
doc2md --help
```

Jika perintah `doc2md` belum ditemukan, pastikan `$HOME/.cargo/bin` sudah ada di `PATH`. Jika Rust dipasang lewat `rustup`, jalankan `. "$HOME/.cargo/env"` atau buka terminal baru.

## Penggunaan

```bash
doc2md laporan.pdf
doc2md '/home/user/dokumen/Ringkasan Proyek.docx' -o hasil.md
doc2md 'D:\Downloads\Dokumen Saya.docx' -o 'D:\Downloads\Hasil.md'
doc2md '/mnt/d/Downloads/Arsip Lama.doc'
```

- Tanpa `-o`, hasil disimpan di folder dokumen sumber dengan ekstensi `.md`.
- Dengan `-o`, tentukan nama atau path file hasil. Folder tujuan harus sudah ada.
- File hasil yang sudah ada tidak ditimpa. Pilih nama lain jika ingin mengulang konversi.
- Path Windows seperti `D:\Downloads\...` dapat dipakai dari terminal WSL. Apit path yang mengandung spasi dengan tanda kutip.

## Format dan batasan

| Input | Mesin konversi | Hasil |
| --- | --- | --- |
| `.docx` | Pandoc | GitHub Flavored Markdown, termasuk heading berbasis style, daftar, dan tabel. Sel gabungan dipecah: konten tetap di sel pertama dan sel sisanya kosong. |
| `.pdf` | Poppler (`pdftotext`) | Teks dari PDF yang memiliki lapisan teks. Layout dan tabel tidak direkonstruksi; PDF hasil scan memerlukan OCR terlebih dahulu. |
| `.doc` | Antiword | Ekstraksi teks dari Word format lama, tanpa jaminan struktur dan layout asli. |

Teks Word yang hanya ditebalkan tidak otomatis menjadi heading Markdown. Gunakan style Heading di dokumen sumber jika judul bagian perlu ikut dikonversi sebagai heading.

## Pengembangan

```bash
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
