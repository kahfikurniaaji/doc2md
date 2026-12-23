# doc2md

[Bahasa Indonesia](README.md) · English

A Rust CLI that converts PDF and Microsoft Word documents to Markdown on Linux or WSL. Conversion runs locally; documents are not uploaded to external services.

## Installation

Install Rust and Cargo first. On Ubuntu or WSL, install the conversion tools:

```bash
sudo apt install pandoc poppler-utils antiword
```

Then install the CLI from source:

```bash
git clone https://github.com/kahfikurniaaji/doc2md.git
cd doc2md
cargo install --locked --path .
doc2md --help
```

If `doc2md` is not found, make sure `$HOME/.cargo/bin` is on your `PATH`. If you installed Rust with `rustup`, run `. "$HOME/.cargo/env"` or open a new terminal.

## Usage

```bash
doc2md report.pdf
doc2md '/home/user/documents/Project Brief.docx' -o output.md
doc2md 'D:\Downloads\My Document.docx' -o 'D:\Downloads\Output.md'
doc2md '/mnt/d/Downloads/Older Document.doc'
```

- Without `-o`, the `.md` file is saved next to the source document.
- Use `-o` to specify an output filename or path. The destination directory must already exist.
- Existing output files are not overwritten. Choose a different filename to run the conversion again.
- Windows paths such as `D:\Downloads\...` work from a WSL terminal. Quote paths that contain spaces.

## Formats and limitations

| Input | Conversion tool | Output |
| --- | --- | --- |
| `.docx` | Pandoc | GitHub Flavored Markdown, including styled headings, lists, and tables. Merged cells are split: the content stays in the first cell, and the remaining cells are left blank. |
| `.pdf` | Poppler (`pdftotext`) | Text extracted from PDFs with a text layer. Layout and tables are not reconstructed. Scanned PDFs need OCR first. |
| `.doc` | Antiword | Text extracted from legacy Word documents, without guaranteed preservation of the original structure or layout. |

Bold text in Word does not automatically become a Markdown heading. Use Word’s built-in Heading styles for section titles you want to convert as headings.

## Development

```bash
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
