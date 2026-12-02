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

Deine Freunde sehen „Hört Trackbeam“ mit Songtitel, Interpret, Fortschrittsbalken und einem Button „Auf Apple Music anhören“. In der Mitgliederliste steht direkt der Songtitel. Auf Wunsch zeigt Trackbeam auch das Albumcover (Einstellungen → „Cover in Discord anzeigen“, standardmäßig aus).

## Screenshots

**So sehen es deine Freunde in Discord** (Cover hier unkenntlich gemacht):

<img src="docs/screenshots/discord-profile.png" width="436" alt="Discord-Profil mit „Hört Trackbeam zu“">

**Die App:**

| macOS | Windows |
|---|---|
| <img src="docs/screenshots/macos-settings.png" width="380" alt="Einstellungen unter macOS"> | <img src="docs/screenshots/windows-settings.png" width="380" alt="Einstellungen unter Windows"> |
| <img src="docs/screenshots/macos-first-run.png" width="260" alt="Autostart-Frage unter macOS"> | <img src="docs/screenshots/windows-first-run.png" width="380" alt="Autostart-Frage unter Windows"> |

Oben: Einstellungen. Unten: die Frage beim ersten Start.

## So funktioniert es

| Teil | macOS | Windows |
|---|---|---|
| Was läuft gerade? | Skript-Schnittstelle der Musik-App (AppleScript) | Windows-Mediensteuerung (SMTC) |
| Anzeige in Discord | Rich Presence über die lokale Discord-App | gleich |
| Cover und Link | Apples öffentliche iTunes-Such-API | gleich |

## Datenschutz

- Trackbeam hat keine eigenen Server, kein Konto und sammelt keine Daten. Es gibt keine Statistik oder Telemetrie.
- **An Discord:** Titel, Interpret, Album und Spielzeit gehen über die lokale Discord-App an Discord – das ist der Zweck der App. Abschaltbar im Menü („Status teilen“, „Für 1 Stunde pausieren“).
- **An Apple:** Bei jedem Songwechsel fragt Trackbeam Apples öffentliche Such-API (itunes.apple.com) nach Interpret und Titel, um den Link „Auf Apple Music anhören“ und gegebenenfalls das Cover zu finden. Ist der Button ausgeschaltet, gibt es keine Anfrage an Apple.
- Das Cover wird nur verlinkt, nie gespeichert, und – wie es Apples Nutzungsbedingungen verlangen – nur zusammen mit dem Link zu Apple Music angezeigt.
- Gespeichert werden nur deine Einstellungen, lokal auf deinem Rechner.

## Installieren

- **macOS** (Apple Silicon und Intel, ab macOS 12): `Trackbeam-macOS.dmg` öffnen und Trackbeam in den Programme-Ordner ziehen.
- **Windows** (10 und 11): `Trackbeam-Windows-Setup.exe` ausführen. Alternativ gibt es `Trackbeam-Windows.msi`.

Die Dateien liegen unter [Releases](https://github.com/mllsm66/Trackbeam-App/releases/latest).

**Prüfsumme (optional):** Jedes Release enthält SHA-256-Prüfsummen (`SHA256-macOS.txt`, `SHA256-Windows.txt`), mit denen du prüfen kannst, dass die Datei unverändert ist.

**Updates:** Trackbeam aktualisiert sich nicht selbst. Neue Versionen findest du unter [Releases](https://github.com/mllsm66/Trackbeam-App/releases/latest).

**Voraussetzungen:** die Discord-Desktop-App (nicht Discord im Browser) mit eingeschaltetem Aktivitätsstatus (*Einstellungen → Aktivitätsprivatsphäre*) und die Apple-Music-App.

**Erster Start auf dem Mac:** Die App ist nicht von Apple notarisiert. macOS blockiert sie deshalb beim ersten Start. Unter *Systemeinstellungen → Datenschutz & Sicherheit* bei Trackbeam auf „Dennoch öffnen“ klicken. Danach fragt macOS, ob Trackbeam die Musik-App steuern darf: erlauben, sonst kann der Titel nicht gelesen werden.

**Erster Start unter Windows:** Erscheint „Der Computer wurde durch Windows geschützt“, auf „Weitere Informationen“ und dann „Trotzdem ausführen“ klicken. Das Trackbeam-Symbol liegt unten rechts in der Taskleiste, eventuell unter dem Pfeil **^**.

**Erster Start allgemein:** Trackbeam fragt einmal, ob es beim Anmelden automatisch starten soll. Änderbar jederzeit in den Einstellungen.

## Lizenz

Trackbeam steht unter der MIT-Lizenz – siehe [LICENSE](LICENSE). Die Lizenzen aller enthaltenen Open-Source-Bibliotheken stehen in der App unter Einstellungen → „Lizenzen“ und liegen jedem Release als `third-party-licenses.html` bei.

## Hinweise

Trackbeam ist ein unabhängiges Projekt und nicht mit Apple Inc. oder Discord Inc. verbunden, von ihnen unterstützt oder genehmigt. Apple Music ist eine Marke der Apple Inc. Discord ist eine Marke der Discord Inc.
