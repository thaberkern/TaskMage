# 🔮 TaskMage

> Moderne, komfortable Terminal-Applikation (TUI) zur Aufgaben- und Todo-Verwaltung in Rust – mit nativer Markdown-Dateipersistenz.

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![Ratatui](https://img.shields.io/badge/TUI-Ratatui_0.29-blue.svg)](https://ratatui.rs/)
[![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-blue.svg)](#lizenz)

---

## Inhaltsverzeichnis

- [Über TaskMage](#über-taskmage)
- [Funktionen](#funktionen)
- [Installation](#installation)
  - [macOS](#macos)
  - [Linux](#linux)
- [Schnellstart](#schnellstart)
- [Tastatursteuerung & Shortcuts](#tastatursteuerung--shortcuts)
- [Markdown-Dateiformat](#markdown-dateiformat)
- [Konfiguration (.taskmage.toml)](#konfiguration-taskmagetoml)

---

## Über TaskMage

**TaskMage** verbindet das Tempo und den Minimalismus der Konsole mit dem Bedienkomfort moderner Benutzeroberflächen. Aufgaben werden direkt in **menschenlesbaren Markdown-Dateien** (`.md`) nach GitHub-Flavored-Markdown-Standard (GFM) gespeichert. Deine Aufgaben bleiben somit uneingeschränkt kompatibel mit Texteditoren, Notiz-Apps (wie Obsidian oder Logseq) und Git-Versionsverwaltungen.

### Benutzeroberfläche

```text
┌─ 🔮 TaskMage • TASKS.md ────────────────────────────────────────────────────────┐
│ Aufgaben (3)                            │ Details                               │
│▶ [ ] Feature bauen @status("In Umse...  │ Titel:     Feature bauen              │
│      #backend !high <!-- id: t-1 -->    │ Status:    [ ] In Umsetzung           │
│  [ ] Dokumentation schreiben #docs !low │ Priorität: High (!high)               │
│  [✓] Initiales Setup #setup             │ Tags:      #backend                   │
│                                         │ Notizen:   Mehrzeilige Beschreibung   │
└─────────────────────────────────────────┴───────────────────────────────────────┘
 [a] Neu  [e] Bearbeiten  [d] Löschen  [Space] Abhaken  [s] Status  [q] Beenden
```

---

## Funktionen

- 🖥️ **Zweispaltiges TUI-Layout (60/40)**:
  - Links: Scrollbare Aufgabenliste mit interaktiven Checkboxen (`[ ]` / `[✓]`), Status, Tags und Prioritäts-Badges.
  - Rechts: Vollständige Detailansicht inklusive mehrzeiliger Notizen, Abschnitt und Metadaten.
- 📊 **Kanban-Board-Ansicht**:
  - Dynamisches Multi-Spalten-Board basierend auf deiner Status-Pipeline.
  - Nahtloser Wechsel zwischen Liste und Kanban-Board über die Zifferntasten `1` und `2`.
  - Karten direkt mit `Shift + ←` / `Shift + →` (oder `H` / `L`) zwischen Statusspalten verschieben.
- 🔄 **Konfigurierbare Status-Workflows**:
  - Unterstützt flexible Workflows: `In Planung` → `Offen` → `In Umsetzung` → `In Test` → `Erledigt`.
  - Beliebig anpassbar in der lokalen Konfigurationsdatei.
- 🏷️ **Prioritäten & Tags**:
  - Farbige Badges für Prioritäten (`!high`, `!medium`, `!low`).
  - Farbige `#tags` zur Kategorisierung.
- 📝 **Interaktive Modale & Formulare**:
  - Aufgaben anlegen (`a`) und bearbeiten (`e`) mit Textfeldern, Status-Pills, Prioritätsauswahl und Buttons (`[ Speichern ]`, `[ Abbrechen ]`).
  - Sicherheitsabfrage vor dem Löschen (`d`).
- 📁 **Automatisches First-Start-Onboarding**:
  - Fragt beim ersten Start im Verzeichnis nach Dateiname und Speicherort (Standard: `TASKS.md`) und initialisiert eine Starter-Datei.
- ⚡ **CLI-Override**:
  - `taskmage --file <pfad>` öffnet jede beliebige Markdown-Datei direkt.

---

## Installation

### 🚀 Schnellinstallation via Cargo (Plattformunabhängig)

Wenn du [Rust & Cargo](https://www.rust-lang.org/) installiert hast, kannst du TaskMage auf **jedem Betriebssystem (macOS & Linux)** direkt aus dem Repository installieren:

```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

Das Binary `taskmage` wird in `$HOME/.cargo/bin/taskmage` abgelegt und steht sofort im Terminal zur Verfügung.

---

### Voraussetzungen (falls Rust noch nicht installiert ist)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

---

### macOS

#### Option A: Homebrew Tap (Empfohlen)
```bash
brew tap thaberkern/tap
brew install taskmage
```

#### Option B: Direkt via Cargo
```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

#### Option C: Aus den Quellen bauen
```bash
# Repository klonen
git clone https://github.com/thaberkern/TaskMage.git
cd TaskMage

# Release-Build erstellen
cargo build --release

# Binary testen oder in den Pfad verschieben
./target/release/taskmage --version
cp ./target/release/taskmage /usr/local/bin/  # optional
```

> **Hinweis für macOS**: Verwende ein UTF-8-fähiges Terminal (z. B. Terminal.app, iTerm2 oder Ghostty), um alle Unicode-Symbole (`✓`, `▶`) optimal darzustellen.

---

### Linux

#### Option A: Direkt via Cargo
```bash
cargo install --git https://github.com/thaberkern/TaskMage.git
```

#### Option B: Aus den Quellen bauen
Voraussetzungen unter Debian/Ubuntu:
```bash
sudo apt update && sudo apt install -y build-essential git
```
Unter Fedora:
```bash
sudo dnf groupinstall "Development Tools" && sudo dnf install -y git
```

Bauen & Installieren:
```bash
git clone https://github.com/thaberkern/TaskMage.git
cd TaskMage
cargo build --release

# In das lokale Benutzer-Bin-Verzeichnis kopieren
mkdir -p ~/.local/bin
cp ./target/release/taskmage ~/.local/bin/
```
Stelle sicher, dass `~/.local/bin` in deiner `PATH`-Variable enthalten ist.

---

## Schnellstart

1. **Installieren**:
   ```bash
   cargo install --git https://github.com/thaberkern/TaskMage.git
   ```

2. **In dein Projekt- oder Notizenverzeichnis wechseln**:
   ```bash
   cd ~/mein-projekt
   ```

3. **TaskMage starten**:
   ```bash
   taskmage
   ```

3. **Ersteinrichtung**: Wenn im Verzeichnis noch keine Konfiguration existiert, öffnet sich der Onboarding-Dialog. Bestätige einfach mit `[Enter]`, um die Standarddatei `TASKS.md` anzulegen.

4. **Alternative Datei öffnen**:
   ```bash
   taskmage --file ~/notizen/todo.md
   # oder kurz:
   taskmage -f custom.md
   ```

---

## Tastatursteuerung & Shortcuts

### Hauptansicht (Listen- & Kanban-Modus)

| Taste | Aktion |
| :--- | :--- |
| `1` | Zur **Listen-Ansicht** wechseln |
| `2` | Zum **Kanban-Board** wechseln |
| `↑` / `k` | Vorherige Aufgabe / Karte auswählen |
| `↓` / `j` | Nächste Aufgabe / Karte auswählen |
| `Space` | Aufgabe abhaken / öffnen (`[ ]` ↔ `[✓]`) |
| `s` | Status weiterschalten (`In Planung` → `Offen` → `In Umsetzung` ...) |
| `c` / `o` | **Einstellungen (Settings)** öffnen (Status-Pipeline verwalten) |
| `a` | **Neue Aufgabe** erstellen (im Kanban-Board mit Spalten-Status vorselektiert) |
| `e` | **Aufgabe bearbeiten** (öffnet Formular) |
| `d` | **Aufgabe löschen** (öffnet Bestätigungsdialog) |
| `q` / `Esc` | TaskMage beenden |

### Spezifisch im Kanban-Board (`[2]`)

| Taste | Aktion |
| :--- | :--- |
| `←` / `h` | Zur linken Status-Spalte wechseln |
| `→` / `l` | Zur rechten Status-Spalte wechseln |
| `Shift + ←` / `H` | Ausgewählte Karte in die **vorherige Spalte verschieben** |
| `Shift + →` / `L` | Ausgewählte Karte in die **nächste Spalte verschieben** |

### Im Einstellungsbereich (Settings `[c]`)

| Taste | Aktion |
| :--- | :--- |
| `↑` / `k` / `↓` / `j` | Status in der Liste auswählen |
| `Shift + ↑` / `K` | Ausgewählten Status in der Pipeline nach oben verschieben |
| `Shift + ↓` / `J` | Ausgewählten Status in der Pipeline nach unten verschieben |
| `Space` | Als **Abschluss-Status [✓]** festlegen |
| `a` | Neuen Status hinzufügen |
| `e` | Ausgewählten Status umbenennen |
| `d` | Status entfernen (mindestens 2 bleiben erhalten) |
| `Tab` | Zwischen Liste, [Speichern] und [Zurück] wechseln |
| `Enter` | Speichern (oder Bearbeiten) |
| `Esc` / `q` / `c` | Zurück zur Aufgabenliste |

### In Dialogen / Formularen (Erstellen & Bearbeiten)

| Taste | Aktion |
| :--- | :--- |
| `Tab` | Zum nächsten Eingabefeld / Button wechseln |
| `Shift + Tab` | Zum vorherigen Feld wechseln |
| `←` / `→` | Status oder Priorität auswählen |
| `Space` | Status/Priorität umschalten oder fokussierten Button betätigen |
| `Enter` | Formular speichern und schließen |
| `Esc` | Abbrechen ohne Speichern |

---

## Markdown-Dateiformat

TaskMage speichert Aufgaben standardkonform im GitHub-Flavored-Markdown-Format:

```markdown
# Aufgaben

## Backlog
- [ ] UI-Layout für TaskMage entwerfen @status("In Umsetzung") #ui #design !high <!-- id: t-1 -->
  Hier steht eine mehrzeilige Notiz oder Beschreibung.
  Beliebiger Fließtext wird eingerückt gespeichert.
- [x] Initiales Setup abschließen @status("Erledigt") <!-- id: t-2 -->
```

- **Checkbox**: `- [ ]` (offen) oder `- [x]` (erledigt).
- **Status-Attribut**: `@status("Status-Name")` für den aktuellen Workflow-Schritt.
- **Tags**: `#tag-name` innerhalb der Task-Zeile.
- **Priorität**: `!high`, `!medium`, `!low` (fehlt die Angabe, gilt keine Priorität).
- **Eindeutige ID**: `<!-- id: <id> -->` als unauffälliger HTML-Kommentar am Zeilenende.
- **Notizen**: Eingerückte Folgezeilen direkt unter der Aufgabe.
- **Überschriften & Text**: Alle Überschriften (`#`, `##`) und sonstigen Markdown-Texte bleiben beim Speichern erhalten.

---

## Konfiguration (.taskmage.toml)

Beim Onboarding wird im aktuellen Verzeichnis automatisch eine `.taskmage.toml` abgelegt:

```toml
# Pfad zur Markdown-Datei (relativ zum Arbeitsverzeichnis oder absolut)
tasks_file = "TASKS.md"

# Konfigurierbare Status-Pipeline
statuses = [
    "In Planung",
    "Offen",
    "In Umsetzung",
    "In Test",
    "Erledigt"
]

# Welcher Status gilt als vollständig abgeschlossen
completed_status = "Erledigt"
```

Du kannst die Status-Pipeline jederzeit an die Workflows deines Teams anpassen!
