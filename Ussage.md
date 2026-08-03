# Alle webp in einem Ordner konvertieren
webp2jpg C:\Pfad\zum\Ordner

# Mit eigener JPEG-Qualität (Standard: 85)
webp2jpg C:\Pfad\zum\Ordner --quality 95

# Nach Konvertierung die .webp Originale löschen
webp2jpg C:\Pfad\zum\Ordner --delete

# Beides kombiniert
webp2jpg C:\Pfad\zum\Ordner -q 90 -d

# Zum Kompilieren
cargo build --release