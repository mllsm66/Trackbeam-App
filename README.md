<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="128" height="128" alt="Trackbeam-Logo">
</p>

<h1 align="center">Trackbeam</h1>

<p align="center">Zeigt in Discord, was du gerade in Apple Music hörst – für macOS und Windows.</p>

<p align="center">
  <a href="https://github.com/mllsm66/Trackbeam-App/releases/latest/download/Trackbeam-macOS.dmg"><b>⬇ Download für macOS</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/mllsm66/Trackbeam-App/releases/latest/download/Trackbeam-Windows-Setup.exe"><b>⬇ Download für Windows</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/mllsm66/Trackbeam-App/releases/latest">Alle Versionen</a>
</p>

Trackbeam funktioniert wie die Spotify-Verknüpfung in Discord, nur für Apple Music. Die App läuft als kleines Symbol in der Menüleiste (macOS) bzw. im Infobereich (Windows).

Deine Freunde sehen „Hört Trackbeam“ mit Songtitel, Interpret, Albumcover, Fortschrittsbalken und einem Button „Auf Apple Music anhören“. In der Mitgliederliste steht direkt der Songtitel.

## Screenshots

| macOS | Windows |
|---|---|
| <img src="docs/screenshots/macos-settings.png" width="380" alt="Einstellungen unter macOS"> | <img src="docs/screenshots/windows-settings.png" width="380" alt="Einstellungen unter Windows"> |
| <img src="docs/screenshots/macos-first-run.png" width="260" alt="Autostart-Frage unter macOS"> | <img src="docs/screenshots/windows-first-run.png" width="380" alt="Autostart-Frage unter Windows"> |

Oben: Einstellungen. Unten: die Frage beim ersten Start. Die Bilder entstehen automatisch beim Build.

## So funktioniert es

| Teil | macOS | Windows |
|---|---|---|
| Was läuft gerade? | Skript-Schnittstelle der Musik-App (AppleScript) | Windows-Mediensteuerung (SMTC) |
| Anzeige in Discord | Rich Presence über die lokale Discord-App | gleich |
| Cover und Link | Apples öffentliche iTunes-Such-API | gleich |

Es werden nur öffentliche Schnittstellen genutzt. Trackbeam sammelt keine Daten. Die einzige Anfrage ins Internet geht an Apples Such-API (Interpret und Titel), um Cover und Link zu finden. Das Cover wird nur verlinkt, nicht gespeichert, und – wie Apples Nutzungsbedingungen für die Such-API es verlangen – nur zusammen mit dem Link „Auf Apple Music anhören“ gezeigt. Wer den Button in den Einstellungen abschaltet, bekommt statt des Covers das Trackbeam-Symbol.

## Einrichtung (nur einmal, nur für den Entwickler)

Nutzer müssen nichts einrichten: Die Discord-App-ID steckt im fertigen Build, alle Nutzer teilen sich dieselbe Discord-Anwendung.

1. **Discord-Anwendung anlegen:** Auf <https://discord.com/developers/applications> „New Application“ und den Namen `Trackbeam` vergeben. Discord zeigt diesen Namen in „Hört …“.
2. **Symbol hochladen:** In der Anwendung unter *Rich Presence → Art Assets* die Datei `assets/discord-icon.png` mit dem Namen `trackbeam` hochladen.
3. **App-ID eintragen:** Die *Application ID* kopieren. Dann entweder
   - in `src-tauri/src/brand.rs` bei `DISCORD_CLIENT_ID` eintragen, oder
   - im GitHub-Repo unter *Settings → Secrets and variables → Actions → Variables* die Variable `TRACKBEAM_DISCORD_CLIENT_ID` anlegen. Die automatischen Builds nutzen sie dann.

## Installieren

- **macOS** (Apple Silicon und Intel, ab macOS 12): `Trackbeam-macOS.dmg` öffnen und Trackbeam in den Programme-Ordner ziehen.
- **Windows** (10 und 11): `Trackbeam-Windows-Setup.exe` ausführen. Alternativ gibt es `Trackbeam-Windows.msi`.

Die Dateien liegen unter [Releases](https://github.com/mllsm66/Trackbeam-App/releases/latest).

**Erster Start auf dem Mac:** Die App ist nicht von Apple notarisiert. Beim ersten Mal mit Rechtsklick → *Öffnen* starten. macOS fragt dann, ob Trackbeam die Musik-App steuern darf: erlauben, sonst kann der Titel nicht gelesen werden.

**Erster Start allgemein:** Trackbeam fragt einmal, ob es beim Anmelden automatisch starten soll. Änderbar jederzeit in den Einstellungen.

## Neue Version veröffentlichen

Auf GitHub unter *Actions → Build → Run workflow* eine Version eintragen (z. B. `v0.1.1`) und starten. Alternativ einen Tag `v…` pushen. Der Build legt dann automatisch ein Release mit den Installern und der Lizenzliste an; die Download-Links oben zeigen immer auf die neueste Version.

Vorher die Versionsnummer in `src-tauri/tauri.conf.json` und `src-tauri/Cargo.toml` anpassen.

## Selbst bauen

Voraussetzungen: [Rust](https://rustup.rs), Node.js und die [Tauri-Voraussetzungen](https://v2.tauri.app/start/prerequisites/).

```sh
npm install -g @tauri-apps/cli@2
cd src-tauri
cargo install cargo-about   # einmalig
cargo about generate about.hbs -o ../ui/third-party-licenses.html
(cd .. && python3 scripts/append_notices.py ui/third-party-licenses.html)
cargo test
tauri dev      # zum Ausprobieren
tauri build    # Installer bauen
```

## Projektaufbau

```
ui/                  Einstellungsfenster (HTML, CSS, JS)
src-tauri/src/
  main.rs            Tray-Menü, Fenster, Autostart-Frage, Abfrage-Schleife
  player.rs          Liest Apple Music (macOS / Windows)
  discord.rs         Discord-Verbindung (lokale IPC)
  artwork.rs         Cover und Link über die iTunes-Such-API
  config.rs          Einstellungen
  brand.rs           Name, Discord-App-ID, Texte – alles an einer Stelle
src-tauri/about.*    Erzeugung der Drittanbieter-Lizenzen
assets/              Symbol-Quellen und Discord-Bild
docs/screenshots/    Screenshots aus dem Build
```

## Lizenz

Trackbeam steht unter der MIT-Lizenz – siehe [LICENSE](LICENSE).

Die Lizenzen aller mitgelieferten Open-Source-Bibliotheken stehen in [`ui/third-party-licenses.html`](ui/third-party-licenses.html). Die Datei ist in die App eingebaut (Einstellungen → „Lizenzen“) und liegt jedem Release bei. Sie wird bei jedem Build neu erzeugt und enthält:

- die Lizenztexte aller Rust-Bibliotheken ([cargo-about](https://github.com/EmbarkStudios/cargo-about)); der Build bricht ab, falls eine Bibliothek eine nicht freigegebene Lizenz hat (Liste in `src-tauri/about.toml`),
- alle NOTICE-Dateien der Bibliotheken (`scripts/append_notices.py`),
- die Hinweise zur Rust-Standardbibliothek und zum unter Windows eingebundenen Microsoft WebView2 Loader (BSD-3-Clause),
- die Fundstelle des Quellcodes jeder Bibliothek (wichtig für die MPL-2.0).

Die Installer zeigen außerdem die MIT-Lizenz von Trackbeam an.

## Hinweise

Trackbeam ist ein unabhängiges Projekt und nicht mit Apple Inc. oder Discord Inc. verbunden, von ihnen unterstützt oder genehmigt. Apple Music ist eine Marke der Apple Inc. Discord ist eine Marke der Discord Inc.
