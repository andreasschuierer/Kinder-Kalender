<div align="center">

<img src="icon.png" width="112" alt="Kinder Kalender Symbol">

# Kinder Kalender

**Betreuung gemeinsam planen – fair, übersichtlich, ohne Streit um Tage.**

Ein Desktop-Programm für getrennte Eltern: Wechselmodell, Schulferien, feste Termine und Geburtstage
in einem Jahreskalender – mit prozentualer Aufteilung, PDF-Überblick und Export in den Apple-Kalender.

[![Download für macOS](https://img.shields.io/badge/Download-macOS%20(.dmg)-6258e6?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/andreasschuierer/Kinder-Kalender/releases/latest/download/Kinder-Kalender-macOS.dmg)

[![Neueste Version](https://img.shields.io/github/v/release/andreasschuierer/Kinder-Kalender?label=Version&color=ec688a)](https://github.com/andreasschuierer/Kinder-Kalender/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/andreasschuierer/Kinder-Kalender/total?label=Downloads&color=6258e6)](https://github.com/andreasschuierer/Kinder-Kalender/releases)
![Plattform](https://img.shields.io/badge/macOS-11%2B%20%C2%B7%20Apple%20Silicon%20%26%20Intel-4e7cf6)
[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-22b174)](LICENSE)
![Gebaut mit Rust](https://img.shields.io/badge/gebaut%20mit-Rust%20%2B%20egui-1c1e2e)

<br>

<img src="docs/screenshots/jahresuebersicht.png" alt="Jahresübersicht: jeder Tag in der Farbe des Elternteils, Übergabetage zweifarbig, Schulferien mit gelbem Rahmen" width="100%">

</div>

---

## Schnellstart – ohne Programmierkenntnisse

1. **[Kinder-Kalender-macOS.dmg herunterladen](https://github.com/andreasschuierer/Kinder-Kalender/releases/latest/download/Kinder-Kalender-macOS.dmg)** (läuft auf Apple Silicon und Intel, ab macOS 11)
2. Die DMG-Datei öffnen und **Kinder Kalender** auf **Programme** ziehen.
3. Beim ersten Start **Rechtsklick auf die App → „Öffnen“**.
   Unter neueren macOS-Versionen ggf. *Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“*.

> **Warum dieser Schritt?** Die App ist kostenlos und nicht über Apples kostenpflichtiges Entwicklerprogramm signiert.
> macOS fragt deshalb beim ersten Start einmal nach. Danach startet sie ganz normal.

Fertig – die App startet mit Beispieldaten (Mama, Papa, zwei Kinder, Bayern). Namen, Farben, Bundesland und Rhythmus passt du in wenigen Minuten an.

---

## Was Kinder Kalender kann

### 🔁 Wechselmodell – als Vorlage, Prozentwert oder Tag für Tag
Jedes 2. Wochenende Do–So, Fr–So, 7/7, 2-2-3, 2-2-5-5 … oder einfach einen Ziel-Anteil per Schieberegler wählen.
Jede Nacht im Rhythmus lässt sich per Klick tauschen; Übergabetage sind zweifarbig markiert.

<img src="docs/screenshots/wechselmodell.png" alt="Wechselmodell mit Vorlagen und Rhythmus-Raster" width="100%">

### ☀ Schulferien je Bundesland – mit eigener Logik
Alle 16 Bundesländer, Ferien 2025–2028 nach [schulferien.org](https://www.schulferien.org/).
Für jede Ferienart eine eigene Regel: **Hälfte/Hälfte**, **wochenweise**, **komplett bei einem Elternteil** – auf Wunsch jährlich wechselnd.
Gesetzliche Feiertage werden je Bundesland automatisch berechnet.

<img src="docs/screenshots/ferien.png" alt="Ferienregeln und Ferientermine" width="100%">

### 🎯 Tage gezielt festlegen – auch viele auf einmal
Klick auf einen Tag zeigt, *warum* die Kinder dort sind, und lässt ihn ändern – inklusive **eigener Übergabezeit** für genau diesen Tag.
Mehrere Tage: **mit der Maus ziehen**, **⌘/Strg-Klick** für einzelne Tage, **Shift-Klick** für einen Zeitraum.
Seltene Ausnahme? **Ganzer Tag ohne Übernachtung**: tagsüber beim anderen Elternteil, die Nacht bleibt wie geplant – mit eigener Uhrzeit, eigenem Kalendereintrag und ohne Einfluss auf die Prozente.

<table>
<tr>
<td width="62%"><img src="docs/screenshots/mehrfachauswahl.png" alt="Mehrere Tage ausgewählt"></td>
<td width="38%"><img src="docs/screenshots/tag-details.png" alt="Tagesdetails mit eigener Übergabezeit"></td>
</tr>
</table>

### 📌 Feste Termine & 🎂 Geburtstage
Dienstreisen, Schichten, Urlaub: Ist ein Elternteil verhindert, sind die Kinder automatisch beim anderen – auch wöchentlich oder alle zwei Wochen.
Kinder-Geburtstage abwechselnd oder fest, Eltern-Geburtstage, Mutter- und Vatertag.

<img src="docs/screenshots/geburtstage.png" alt="Geburtstage und Familie" width="100%">

### 🗓 Januar des Folgejahres mitplanen
Ein Schalter neben der Jahreszahl zeigt den Januar des nächsten Jahres gleich mit – in der Übersicht, im PDF und im Kalender-Export. Die Prozente beziehen sich weiterhin auf das gewählte Jahr.

### 📊 Aufteilung in Prozent
Gesamtjahr, Schulzeit, Ferien und Wochenenden – plus Anzahl der Übergaben und Konflikte. Am Ende zählt das Verhältnis.

### 📄 PDF-Überblick & 📅 Apple Kalender
Zwei Seiten zum Ausdrucken oder Teilen: der farbige Jahreskalender und eine Auswertung.
Dazu eine Kalenderdatei mit Terminen „Kids bei Mama“ / „Kids bei Papa“ von Übergabe zu Übergabe – mit Erinnerung, für Apple Kalender, Google und Outlook.

<table>
<tr>
<td><img src="docs/screenshots/pdf-kalender.png" alt="PDF Seite 1: Jahreskalender"></td>
<td><img src="docs/screenshots/pdf-auswertung.png" alt="PDF Seite 2: Auswertung"></td>
</tr>
</table>

<img src="docs/screenshots/export.png" alt="PDF- und Kalender-Export" width="100%">

### 👥 Gemeinsam planen
Am Ende ist es ein gemeinsames Ergebnis:
- **Gemeinsame Datei** in einem geteilten Ordner (iCloud Drive, Dropbox, Google Drive, OneDrive) – Änderungen der anderen Seite erscheinen nach wenigen Sekunden.
- **Ohne Cloud:** Plan als Datei per Mail oder AirDrop hin- und herschicken.
- **Verlauf:** wer hat wann was geändert.
- **Zustimmung:** beide bestätigen den Plan – ändert sich danach etwas, wird die Zustimmung als veraltet markiert. „Gemeinsam bestätigt“ steht auch im PDF.

<img src="docs/screenshots/gemeinsam.png" alt="Gemeinsam planen" width="100%">

---

## Daten & Datenschutz

- Kein Konto, kein Server, keine Werbung, kein Tracking.
- Der Plan liegt nur auf deinem Mac (`~/Library/Application Support/Kinder Kalender/plan.json`) – oder in der gemeinsamen Datei, die ihr selbst auswählt.
- Persönliche Pläne (`*.kinderplan`) sind über `.gitignore` vom Repository ausgeschlossen.

## Selbst bauen (für Entwickler)

Voraussetzung: [Rust](https://rustup.rs)

```sh
git clone https://github.com/andreasschuierer/Kinder-Kalender.git
cd Kinder-Kalender
cargo run --release
```

Mac-App, Zip und DMG erzeugen (Apple Silicon + Intel, wenn das Intel-Ziel installiert ist):

```sh
rustup target add x86_64-apple-darwin   # einmalig, für Intel-Macs
./make-mac-app.sh                       # → dist/Kinder Kalender.app, .zip und .dmg
```

Bildschirmfoto für Tests: `kinder_kalender --screenshot bild.png`

## Quellen & Hinweise

- Schulferien: [schulferien.org](https://www.schulferien.org/) (Stand Dezember 2026) – ohne Gewähr, im Programm änderbar.
- Kinder Kalender ist ein Planungswerkzeug und ersetzt keine rechtliche Beratung oder Umgangsvereinbarung.

## Lizenz

[MIT](LICENSE) © 2026 Andreas Schuierer · Verwendete Bibliotheken und Schriften: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
