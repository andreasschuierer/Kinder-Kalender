# Kinder Kalender

Ein Desktop-Programm für getrennte Eltern, um die Kinderbetreuung übers Jahr zu planen – übersichtlich, fair und gemeinsam.

## Was es kann

- **Wechselmodell** als Vorlage (z. B. jedes 2. Wochenende Do–So, 7/7, 2-2-3, 2-2-5-5), als Prozentwert oder Tag für Tag
- **Schulferien je Bundesland** (2025–2028) mit eigenen Regeln: Hälfte/Hälfte, wochenweise, komplett bei einem Elternteil, jährlich wechselnd
- **Feste Termine** der Eltern (verhindert / mit Kindern, auch wiederkehrend) – der Plan richtet sich danach
- **Geburtstage** von Kindern und Eltern, Mutter- und Vatertag
- **Übergabetage** zweifarbig, Standard-Übergabezeit plus eigene Uhrzeit für einzelne Tage
- **Mehrere Tage auf einmal** auswählen (Ziehen, ⌘/Strg-Klick, Shift-Klick) und zuweisen
- **Prozentuale Aufteilung** (Gesamtjahr, Schulzeit, Ferien, Wochenenden)
- **PDF-Überblick** (Jahreskalender + Auswertung) und **iCal-Export** für Apple Kalender („Kids bei Mama“ / „Kids bei Papa“)
- **Gemeinsam planen**: gemeinsame Datei in iCloud Drive/Dropbox mit automatischem Abgleich, Verlauf und Zustimmung beider Eltern

## Installieren (macOS)

Die fertige App entsteht mit `./make-mac-app.sh` in `dist/` (Apple Silicon und Intel).
Da sie nicht aus dem App Store kommt, beim ersten Start: Rechtsklick → „Öffnen“
(oder Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“).

## Selbst bauen

Voraussetzung: [Rust](https://rustup.rs)

```sh
git clone https://github.com/andreasschuierer/Kinder-Kalender.git
cd Kinder-Kalender
cargo run --release
```

## Daten & Datenschutz

Der Plan wird nur lokal gespeichert (macOS: `~/Library/Application Support/Kinder Kalender/plan.json`)
bzw. in der gemeinsamen Datei, die ihr selbst wählt. Es gibt keinen Server und kein Konto.
Persönliche Pläne (`*.kinderplan`) werden über `.gitignore` nicht ins Repository übernommen.

## Quellen

- Schulferien: [schulferien.org](https://www.schulferien.org/) (Stand Dezember 2026) – ohne Gewähr, im Programm änderbar
- Gesetzliche Feiertage werden je Bundesland berechnet

## Lizenz

MIT – siehe [LICENSE](LICENSE). Verwendete Bibliotheken und Schriften: siehe [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
