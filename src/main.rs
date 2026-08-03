use clap::Parser;
use rayon::prelude::*;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "webp2jpg")]
#[command(about = "Konvertiert alle .webp Dateien in einem Ordner (rekursiv) zu .jpg")]
struct Args {
    #[arg(help = "Zielordner")]
    path: PathBuf,

    #[arg(short, long, default_value = "85", help = "JPEG Qualität (1-100)")]
    quality: u8,

    #[arg(short, long, help = "Original .webp Dateien nach Konvertierung löschen")]
    delete: bool,
}

fn main() {
    let args = Args::parse();

    if !args.path.exists() || !args.path.is_dir() {
        eprintln!("Fehler: '{}' ist kein gültiger Ordner.", args.path.display());
        std::process::exit(1);
    }

    let files: Vec<PathBuf> = WalkDir::new(&args.path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("webp"))
                .unwrap_or(false)
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    if files.is_empty() {
        println!("Keine .webp Dateien gefunden in '{}'.", args.path.display());
        return;
    }

    println!("Gefunden: {} .webp Datei(en) - starte Konvertierung...\n", files.len());

    let results: Vec<(PathBuf, Result<(), String>)> = files
        .par_iter()
        .map(|webp_path| {
            let jpg_path = webp_path.with_extension("jpg");
            let result = image::open(webp_path)
                .map_err(|e| format!("Lesen fehlgeschlagen: {e}"))
                .and_then(|img| {
                    let mut out = std::fs::File::create(&jpg_path)
                        .map_err(|e| format!("Datei erstellen fehlgeschlagen: {e}"))?;
                    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, args.quality);
                    encoder
                        .encode_image(&img)
                        .map_err(|e| format!("Kodierung fehlgeschlagen: {e}"))
                });
            (webp_path.clone(), result)
        })
        .collect();

    let mut ok = 0usize;
    let mut err = 0usize;

    for (path, result) in &results {
        match result {
            Ok(_) => {
                println!("OK  {}", path.display());
                ok += 1;
                if args.delete {
                    if let Err(e) = std::fs::remove_file(path) {
                        eprintln!("  Konnte Original nicht loeschen: {e}");
                    }
                }
            }
            Err(e) => {
                eprintln!("ERR {} -> {}", path.display(), e);
                err += 1;
            }
        }
    }

    println!("\nFertig: {} konvertiert, {} fehlgeschlagen.", ok, err);
}
