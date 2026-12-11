# Theokratische Notizen

Deutschsprachiger Nachbau der Notizen-App als Desktop- und Android-App.
Alles läuft ohne Konto und ohne Cloud. Die Premium-Funktionen sind
freigeschaltet, und die eigenen Daten lassen sich als Datei exportieren
und wieder importieren.

## Fertige Dateien

- `Theokratische-Notizen-x86_64.AppImage` – für den Linux-Desktop
  (ausführbar machen, dann doppelklicken)
- `Theokratische-Notizen.apk` – für Android

## Was drin steckt

- Notizen anlegen, suchen, bearbeiten und in Bereichen ordnen
  (Persönliches Studium, Zusammenkünfte, Dienst, Gedanken)
- Kongress- und Kreiskongressprogramme mit Notizen zu jedem Programmpunkt
- Einstellungen für Schriftgröße, Darstellung und Design
- Export und Import aller Daten als JSON-Datei
- Bilder und Dokumentation: `shots/`, `MECHANICS.md`, `mechanics.json`

Der Quelltext liegt in `src/`, die Schriftdateien in `assets/`,
die Bauanleitungen für Android und AppImage in `android/` und `appimage/`.

## Selbst bauen

```sh
cargo build --release
./target/release/theokratische-notizen
```

Ein Bildschirmfoto der laufenden App erzeugen:

```sh
cargo run -- --screenshot shots/aktuell.png
```

Die Pakete entstehen mit `android/build-apk.sh` und
`appimage/build-appimage.sh`.

## Auf GitHub veröffentlichen

Das Repository ist `git@github.com:trstnjmn/JW-Notizen.git`.
Die Befehle zum Veröffentlichen (im Ordner `app/` ausführen):

```sh
git remote add origin git@github.com:trstnjmn/JW-Notizen.git
git branch -M main
git push -u origin main
```
