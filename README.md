# doc2md

Bahasa Indonesia · [English](README.en.md)

CLI Rust untuk mengonversi PDF dan Microsoft Word menjadi Markdown di Linux, WSL, atau Windows. Konversi berlangsung lokal; dokumen tidak diunggah ke layanan eksternal.

## Unduh binary

- [Linux / WSL x86-64](https://github.com/kahfikurniaaji/doc2md/raw/refs/heads/main/downloads/doc2md-linux-x86_64) — jalankan `chmod +x doc2md-linux-x86_64`, lalu `./doc2md-linux-x86_64 --help`.
- [Windows x86-64 (.exe)](https://github.com/kahfikurniaaji/doc2md/raw/refs/heads/main/downloads/doc2md-windows-x86_64.exe) — buka PowerShell di folder unduhan dan jalankan `.\doc2md-windows-x86_64.exe --help`.

Binary tidak memerlukan Rust atau Cargo, tetapi tidak membundel mesin konversi. Di Ubuntu/WSL, instal `pandoc`, `poppler-utils`, dan `antiword` sesuai kebutuhan. Di Windows, tambahkan `pandoc.exe` untuk DOCX, `pdftotext.exe` untuk PDF, atau `antiword.exe` untuk DOC ke `PATH`, sesuai format yang ingin dikonversi.

## Instalasi dari source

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
