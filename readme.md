# webp2jpg

*[Deutsch](#deutsch) | [English](#english)*

---

## Deutsch

Ein schnelles, paralleles CLI-Tool in Rust, das `.webp` Dateien in einem Ordner rekursiv zu `.jpg` konvertiert.

### Funktionen

- **Rekursive Suche** – findet alle `.webp` Dateien in einem Ordner und dessen Unterordnern
- **Parallele Verarbeitung** – nutzt [rayon](https://github.com/rayon-rs/rayon), um mehrere Dateien gleichzeitig zu konvertieren und alle CPU-Kerne auszunutzen
- **Einstellbare JPEG-Qualität** – Ausgabequalität frei wählbar (1–100)
- **Optionales Aufräumen** – löscht die Original-`.webp` Dateien nach erfolgreicher Konvertierung
- **Übersichtliche Zusammenfassung** – zeigt den Status pro Datei sowie eine finale Erfolgs-/Fehler-Zählung

### Installation

**Voraussetzungen:** [Rust](https://www.rust-lang.org/tools/install) 1.85 oder neuer (erforderlich für Edition 2024)

```bash
rustc --version
rustup update stable
```

**Aus dem Quellcode bauen:**

```bash
git clone https://github.com/zaross/webp2jpg.git
cd webp2jpg
cargo build --release
```

Die fertige Binary liegt danach hier:

```
target/release/webp2jpg      # Linux/macOS
target\release\webp2jpg.exe  # Windows
```

### Verwendung

```bash
webp2jpg <PFAD> [OPTIONEN]
```

**Argumente**

| Argument | Beschreibung |
|---|---|
| `<PFAD>` | Zielordner, der nach `.webp` Dateien durchsucht wird (erforderlich) |

**Optionen**

| Option | Kurzform | Standard | Beschreibung |
|---|---|---|---|
| `--quality <QUALITY>` | `-q` | `85` | JPEG-Ausgabequalität (1–100) |
| `--delete` | `-d` | aus | Löscht die Original-`.webp` Datei nach erfolgreicher Konvertierung |
| `--help` | `-h` | | Zeigt die Hilfe an |

**Beispiele**

```bash
# Alle .webp Dateien in einem Ordner konvertieren
webp2jpg C:\Pfad\zum\Ordner

# Mit eigener JPEG-Qualität (Standard: 85)
webp2jpg C:\Pfad\zum\Ordner --quality 95

# Nach der Konvertierung die .webp Originale löschen
webp2jpg C:\Pfad\zum\Ordner --delete

# Beides kombiniert
webp2jpg C:\Pfad\zum\Ordner -q 90 -d
```

### Funktionsweise

1. Der angegebene Ordner wird rekursiv mit [walkdir](https://github.com/BurntSushi/walkdir) durchsucht.
2. Jede Datei mit der Endung `.webp` (Groß-/Kleinschreibung wird ignoriert) wird gesammelt.
3. Alle Dateien werden parallel mit [rayon](https://github.com/rayon-rs/rayon) und dem [image](https://github.com/image-rs/image) Crate konvertiert.
4. Jede `.webp` Datei wird als `.jpg` Datei mit demselben Namen im selben Ordner gespeichert.
5. Ist `--delete` gesetzt, wird die Original-`.webp` Datei nur nach erfolgreicher Konvertierung entfernt.
6. Am Ende wird eine Zusammenfassung mit der Anzahl erfolgreicher und fehlgeschlagener Konvertierungen ausgegeben.

### Abhängigkeiten

| Crate | Zweck |
|---|---|
| [`clap`](https://crates.io/crates/clap) | Parsen der Kommandozeilenargumente |
| [`rayon`](https://crates.io/crates/rayon) | Parallele Iteration/Verarbeitung |
| [`walkdir`](https://crates.io/crates/walkdir) | Rekursives Durchlaufen von Verzeichnissen |
| [`image`](https://crates.io/crates/image) | Bild-Dekodierung (WebP) und -Kodierung (JPEG) |

---

## English

A fast, parallel CLI tool written in Rust that recursively converts `.webp` files in a folder to `.jpg`.

### Features

- **Recursive search** – finds all `.webp` files in a folder and its subfolders
- **Parallel processing** – uses [rayon](https://github.com/rayon-rs/rayon) to convert multiple files at once, making full use of your CPU cores
- **Adjustable JPEG quality** – control the output quality (1–100)
- **Optional cleanup** – delete the original `.webp` files after a successful conversion
- **Clear summary** – prints per-file status and a final count of successes/failures

### Installation

**Prerequisites:** [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer (required for Edition 2024)

```bash
rustc --version
rustup update stable
```

**Build from source:**

```bash
git clone https://github.com/zaross/webp2jpg.git
cd webp2jpg
cargo build --release
```

The compiled binary will be located at:

```
target/release/webp2jpg      # Linux/macOS
target\release\webp2jpg.exe  # Windows
```

### Usage

```bash
webp2jpg <PATH> [OPTIONS]
```

**Arguments**

| Argument | Description |
|---|---|
| `<PATH>` | Target folder to scan for `.webp` files (required) |

**Options**

| Option | Short | Default | Description |
|---|---|---|---|
| `--quality <QUALITY>` | `-q` | `85` | JPEG output quality (1–100) |
| `--delete` | `-d` | off | Delete the original `.webp` file after a successful conversion |
| `--help` | `-h` | | Show help |

**Examples**

```bash
# Convert all .webp files in a folder
webp2jpg C:\path\to\folder

# Use a custom JPEG quality (default: 85)
webp2jpg C:\path\to\folder --quality 95

# Delete the original .webp files after conversion
webp2jpg C:\path\to\folder --delete

# Combine both options
webp2jpg C:\path\to\folder -q 90 -d
```

### How it works

1. The given folder is walked recursively with [walkdir](https://github.com/BurntSushi/walkdir).
2. Every file with a `.webp` extension (case-insensitive) is collected.
3. All files are converted in parallel using [rayon](https://github.com/rayon-rs/rayon) and the [image](https://github.com/image-rs/image) crate.
4. Each `.webp` file is saved as a `.jpg` file with the same name, in the same folder.
5. If `--delete` is set, the original `.webp` file is removed only after a successful conversion.
6. A summary is printed showing how many files succeeded and how many failed.

### Dependencies

| Crate | Purpose |
|---|---|
| [`clap`](https://crates.io/crates/clap) | Command-line argument parsing |
| [`rayon`](https://crates.io/crates/rayon) | Parallel iteration/processing |
| [`walkdir`](https://crates.io/crates/walkdir) | Recursive directory traversal |
| [`image`](https://crates.io/crates/image) | Image decoding (WebP) and encoding (JPEG) |

---

## License

MIT