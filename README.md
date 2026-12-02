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

Es werden nur öffentliche Schnittstellen genutzt. Trackbeam sammelt keine Daten. Die einzige Anfrage ins Internet geht an Apples Such-API (Interpret und Titel), um den Link zum Song zu finden – und, falls eingeschaltet, das Cover. Das Cover wird nur verlinkt, nicht gespeichert, und nur zusammen mit dem Link „Auf Apple Music anhören“ gezeigt, wie es Apples Nutzungsbedingungen für die Such-API verlangen.

## Installieren

- **macOS** (Apple Silicon und Intel, ab macOS 12): `Trackbeam-macOS.dmg` öffnen und Trackbeam in den Programme-Ordner ziehen.
- **Windows** (10 und 11): `Trackbeam-Windows-Setup.exe` ausführen. Alternativ gibt es `Trackbeam-Windows.msi`.

Die Dateien liegen unter [Releases](https://github.com/mllsm66/Trackbeam-App/releases/latest).

**Voraussetzungen:** die Discord-Desktop-App (nicht Discord im Browser) mit eingeschaltetem Aktivitätsstatus (*Einstellungen → Aktivitätsprivatsphäre*) und die Apple-Music-App.

**Erster Start auf dem Mac:** Die App ist nicht von Apple notarisiert. macOS blockiert sie deshalb beim ersten Start. Unter *Systemeinstellungen → Datenschutz & Sicherheit* bei Trackbeam auf „Dennoch öffnen“ klicken. Danach fragt macOS, ob Trackbeam die Musik-App steuern darf: erlauben, sonst kann der Titel nicht gelesen werden.

**Erster Start unter Windows:** Erscheint „Der Computer wurde durch Windows geschützt“, auf „Weitere Informationen“ und dann „Trotzdem ausführen“ klicken. Das Trackbeam-Symbol liegt unten rechts in der Taskleiste, eventuell unter dem Pfeil **^**.

**Erster Start allgemein:** Trackbeam fragt einmal, ob es beim Anmelden automatisch starten soll. Änderbar jederzeit in den Einstellungen.

## Lizenz

Trackbeam steht unter der MIT-Lizenz – siehe [LICENSE](LICENSE). Die Lizenzen aller enthaltenen Open-Source-Bibliotheken stehen in der App unter Einstellungen → „Lizenzen“ und liegen jedem Release als `third-party-licenses.html` bei.

## Hinweise

Trackbeam ist ein unabhängiges Projekt und nicht mit Apple Inc. oder Discord Inc. verbunden, von ihnen unterstützt oder genehmigt. Apple Music ist eine Marke der Apple Inc. Discord ist eine Marke der Discord Inc.
