use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "Pemakaian: doc2md <file.pdf|file.docx|file.doc> [-o hasil.md]";
const HELP: &str = r#"doc2md — Konversi PDF atau Word ke Markdown.

Pemakaian:
  doc2md <file.pdf|file.docx|file.doc> [-o hasil.md]
  doc2md --help

Opsi:
  -o <hasil.md>  Tentukan lokasi file hasil.
  -h, --help    Tampilkan bantuan ini.

Contoh dari terminal WSL:
  doc2md 'D:\Downloads\Dokumen Saya.pdf'
  doc2md '/mnt/d/Downloads/Dokumen Saya.docx' -o 'D:\Downloads\Hasil.md'

Tanpa -o, file .md dibuat di folder dokumen sumber.
File hasil yang sudah ada tidak ditimpa. Apit path dengan kutip jika ada spasi.
DOCX: sel tabel gabungan dipecah; isi tetap di sel pertama dan sel sisanya kosong.
PDF dan DOC diekstrak sebagai teks.
PDF hasil scan perlu OCR terlebih dahulu.

Dependensi: pandoc untuk DOCX, pdftotext untuk PDF, dan antiword untuk DOC.
Linux/WSL: sudo apt install pandoc poppler-utils antiword
Windows: pastikan program konversi tersedia di PATH."#;

fn normalize_path(path: PathBuf) -> Result<PathBuf, String> {
    let bytes = path.as_os_str().as_encoded_bytes();
    if cfg!(windows)
        || !matches!(bytes, [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic())
    {
        return Ok(path);
    }
    let output = Command::new("wslpath")
        .args(["-u", "-a"])
        .arg(&path)
        .output()
        .map_err(|err| format!("Tidak bisa menjalankan wslpath: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "Path Windows tidak bisa diterjemahkan: {}",
            path.display()
        ));
    }
    let translated =
        String::from_utf8(output.stdout).map_err(|_| "Path hasil wslpath bukan UTF-8")?;
    let translated = PathBuf::from(translated.trim_end_matches('\n'));
    if !translated.is_absolute() {
        return Err(format!(
            "Path Windows tidak bisa diterjemahkan: {}",
            path.display()
        ));
    }
    Ok(translated)
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or(USAGE)?;
    if (input == "-h" || input == "--help") && args.len() == 0 {
        println!("{HELP}");
        return Ok(());
    }
    let input = normalize_path(PathBuf::from(input))?;
    let output = match args.next() {
        None => input.with_extension("md"),
        Some(flag) if flag == "-o" => normalize_path(PathBuf::from(args.next().ok_or(USAGE)?))?,
        Some(_) => return Err(USAGE.into()),
    };
    if args.next().is_some() || !extension_is(&output, "md") {
        return Err(USAGE.into());
    }
    let source =
        std::path::absolute(&input).map_err(|err| format!("{}: {err}", input.display()))?;
    if !source.is_file() {
        return Err(format!("{} bukan file biasa", input.display()));
    }
    let mut command;
    let package;
    let plain;
    if extension_is(&input, "docx") {
        package = "pandoc";
        plain = false;
        command = Command::new("pandoc");
        command
            .args(["-f", "docx", "-t", "gfm", "--wrap=none"])
            .arg(source);
    } else if extension_is(&input, "pdf") {
        package = "poppler-utils";
        plain = true;
        command = Command::new("pdftotext");
        command
            .args(["-enc", "UTF-8", "-nopgbrk"])
            .arg(source)
            .arg("-");
    } else if extension_is(&input, "doc") {
        package = "antiword";
        plain = true;
        command = Command::new("antiword");
        command.args(["-m", "UTF-8.txt"]).arg(source);
    } else {
        return Err(USAGE.into());
    }
    let program = command.get_program().to_string_lossy().into_owned();
    let result = if plain {
        command.output()
    } else {
        run_pandoc(command)
    }
    .map_err(|err| {
        if err.kind() == io::ErrorKind::NotFound {
            if cfg!(windows) {
                format!("Dependensi tidak tersedia: tambahkan {program}.exe ke PATH Windows")
            } else {
                format!("Dependensi tidak tersedia. Pasang dengan: sudo apt install {package}")
            }
        } else {
            format!("Konversi gagal: {err}")
        }
    })?;
    if !result.status.success() {
        return Err(format!(
            "Konversi gagal ({}): {}",
            result.status,
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    let text = String::from_utf8(result.stdout).map_err(|_| "Hasil konversi bukan UTF-8")?;
    let text = text.trim();
    if text.is_empty() {
        return Err("Tidak ada teks yang bisa diekstrak. Untuk PDF hasil scan, jalankan OCR terlebih dahulu.".into());
    }
    let markdown = if plain {
        escape_plain(text)
    } else {
        text.to_owned()
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .map_err(|err| format!("{}: {err}", output.display()))?;
    writeln!(file, "{markdown}").map_err(|err| format!("{}: {err}", output.display()))?;
    println!("{}", output.display());
    Ok(())
}

fn run_pandoc(mut command: Command) -> io::Result<std::process::Output> {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let filter = env::temp_dir().join(format!(
        "doc2md-{}-{}.lua",
        std::process::id(),
        nonce.as_nanos()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&filter)?;
    let written = file.write_all(include_bytes!("tables.lua"));
    drop(file);
    let result = written.and_then(|()| command.arg("--lua-filter").arg(&filter).output());
    let _ = fs::remove_file(filter);
    result
}

fn extension_is(path: &Path, expected: &str) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}

fn escape_plain(text: &str) -> String {
    text.lines()
        .map(|line| {
            let mut escaped = String::new();
            for ch in line.trim().chars() {
                if matches!(
                    ch,
                    '\\' | '`'
                        | '*'
                        | '_'
                        | '{'
                        | '}'
                        | '['
                        | ']'
                        | '<'
                        | '>'
                        | '#'
                        | '+'
                        | '-'
                        | '.'
                        | '!'
                        | '|'
                        | '~'
                        | '&'
                        | ')'
                        | '='
                ) {
                    escaped.push('\\');
                }
                escaped.push(ch);
            }
            escaped
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("doc2md: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_plain_text_without_losing_unicode() {
        assert_eq!(
            escape_plain("# Judul\n\n1. Biaya – Rp50.000"),
            "\\# Judul\n\n1\\. Biaya – Rp50\\.000"
        );
    }

    #[test]
    fn recognizes_uppercase_extension() {
        assert!(extension_is(Path::new("Dokumen.DOCX"), "docx"));
    }
}
