# Trackbeam

Zeigt in Discord, was du gerade in Apple Music hörst – wie die Spotify-Verknüpfung, nur für Apple Music. Läuft auf macOS und Windows als kleines Symbol in der Menüleiste bzw. im Infobereich.

Deine Freunde sehen „Hört Trackbeam“ mit Songtitel, Interpret, Albumcover, Fortschrittsbalken und einem Button „Auf Apple Music anhören“. In der Mitgliederliste steht direkt der Songtitel.

## So funktioniert es

| Teil | macOS | Windows |
|---|---|---|
| Was läuft gerade? | Skript-Schnittstelle der Musik-App (AppleScript) | Windows-Mediensteuerung (SMTC) |
| Anzeige in Discord | Rich Presence über die lokale Discord-App | gleich |
| Cover und Link | Apples öffentliche iTunes-Such-API | gleich |

Es werden nur öffentliche Schnittstellen genutzt. Trackbeam sammelt keine Daten. Die einzige Anfrage ins Internet geht an Apples Such-API (Interpret und Titel), um Cover und Link zu finden. Das Cover wird nur verlinkt, nicht gespeichert.

## Einrichtung (nur einmal, nur für den Entwickler)

Nutzer müssen nichts einrichten: Die Discord-App-ID steckt im fertigen Build, alle Nutzer teilen sich dieselbe Discord-Anwendung.

1. **Discord-Anwendung anlegen:** Auf <https://discord.com/developers/applications> „New Application“ und den Namen `Trackbeam` vergeben. Discord zeigt diesen Namen in „Hört …“.
2. **Symbol hochladen:** In der Anwendung unter *Rich Presence → Art Assets* die Datei `assets/discord-icon.png` mit dem Namen `trackbeam` hochladen.
3. **App-ID eintragen:** Die *Application ID* kopieren. Dann entweder
   - in `src-tauri/src/brand.rs` bei `DISCORD_CLIENT_ID` eintragen, oder
   - im GitHub-Repo unter *Settings → Secrets and variables → Actions → Variables* die Variable `TRACKBEAM_DISCORD_CLIENT_ID` anlegen. Die automatischen Builds nutzen sie dann.

## Herunterladen

Jeder Push baut die App automatisch (GitHub Actions → „Build“). Unter dem jeweiligen Lauf liegen bei *Artifacts* die Dateien:

- **macOS:** `.dmg` (Apple Silicon und Intel)
- **Windows:** `.exe`-Installer oder `.msi`

**Erster Start auf dem Mac:** Die App ist nicht von Apple notarisiert. Beim ersten Mal mit Rechtsklick → *Öffnen* starten. macOS fragt dann, ob Trackbeam die Musik-App steuern darf: erlauben, sonst kann der Titel nicht gelesen werden.

**Erster Start allgemein:** Trackbeam fragt einmal, ob es beim Anmelden automatisch starten soll. Änderbar jederzeit in den Einstellungen.

## Selbst bauen

Voraussetzungen: [Rust](https://rustup.rs), Node.js und die [Tauri-Voraussetzungen](https://v2.tauri.app/start/prerequisites/).

```sh
npm install -g @tauri-apps/cli@2
cd src-tauri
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
assets/              Symbol-Quellen und Discord-Bild
```

## Lizenz

MIT – siehe [LICENSE](LICENSE).

## Hinweise

Trackbeam ist ein unabhängiges Projekt und nicht mit Apple Inc. oder Discord Inc. verbunden, von ihnen unterstützt oder genehmigt. Apple Music ist eine Marke der Apple Inc. Discord ist eine Marke der Discord Inc.
