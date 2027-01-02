# BK-Scoreboard

[![Build](https://github.com/CJanne/bk-scoreboard/actions/workflows/build.yml/badge.svg)](https://github.com/CJanne/bk-scoreboard/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/CJanne/bk-scoreboard)](https://github.com/CJanne/bk-scoreboard/releases/latest)
[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue)](LICENSE)

Digitale Zähltafel für **Billardkegeln** (Partie in die Vollen). Sie läuft im Vollbild, wird komplett mit dem
Num-Block bedient und speichert jede Partie für spätere Auswertungen. Es gibt sie für Windows, macOS, Linux
und als Browser-Version.

**[Im Browser ausprobieren](https://cjanne.github.io/bk-scoreboard/)** ·
**[Herunterladen](https://github.com/CJanne/bk-scoreboard/releases/latest)**

![Zähltafel während einer Partie](docs/zaehltafel.png)

## Inhalt

- [Funktionen](#funktionen)
- [Installation](#installation)
- [Erste Partie](#erste-partie)
- [Tastenbelegung](#tastenbelegung)
- [Telefon und Tablet](#telefon-und-tablet)
- [Einstellungen](#einstellungen)
- [Die Zähltafel lesen](#die-zähltafel-lesen)
- [Stoß korrigieren](#stoß-korrigieren)
- [2 x 50 Stoß auf zwei Tischen](#2-x-50-stoß-auf-zwei-tischen)
- [Auswertung und Statistik](#auswertung-und-statistik)
- [Daten sichern und übertragen](#daten-sichern-und-übertragen)
- [Datenbank](#datenbank)
- [Was gezählt wird](#was-gezählt-wird)
- [Häufige Fragen](#häufige-fragen)
- [Für Entwickler](#für-entwickler)
- [Lizenz](#lizenz)

## Funktionen

- Spielarten **100 Stoß**, **50 Stoß** und **2 x 50 Stoß** mit Tischwechsel
- Eingabe **ohne Enter**: Eine Ziffer bucht den Stoß sofort
- **Prognose**, die sich nach jedem Stoß neu berechnet
- Korrektur jedes einzelnen Stoßes, auch noch nach der Partie
- Jeder Stoß wird sofort gespeichert; nach einem Stromausfall geht es an derselben Stelle weiter
- Spielanalyse, Zehnerserien, Verlaufskurve und druckbarer Partiebericht
- Rangliste nach Generaldurchschnitt (GD), Formkurve und Stoßverteilung je Spieler
- Export als CSV für Excel und als JSON zum Abgleich zwischen mehreren PCs
- Kein Konto, kein Server: Alle Daten bleiben auf dem eigenen Gerät

## Installation

Die fertigen Programme liegen unter [Releases](https://github.com/CJanne/bk-scoreboard/releases/latest).

| System | Datei |
|---|---|
| Windows (64 Bit) | `bk-scoreboard-windows-x86_64.zip` |
| macOS ab 11 (Apple Silicon und Intel) | `bk-scoreboard-macos-universal.zip` |
| Linux (x86_64, glibc ab 2.39, z. B. Ubuntu 24.04) | `bk-scoreboard-linux-x86_64.tar.gz` |
| Eigener Webserver | `bk-scoreboard-web.zip` |

Die Programme sind nicht kostenpflichtig signiert. Windows und macOS warnen deshalb beim ersten Start. Mit
`SHA256SUMS.txt` aus dem Release lässt sich prüfen, ob ein Download unverändert ist.

**Windows:** ZIP entpacken und `bk-scoreboard.exe` starten. Erscheint die SmartScreen-Warnung,
„Weitere Informationen“ und dann „Trotzdem ausführen“ wählen.
Das Programm zeichnet mit DirectX 12 und weicht, falls das nicht geht, auf OpenGL aus. Startet es nicht, steht
der Grund in `%APPDATA%\BK-Scoreboard\data\start.log`. Mit `bk-scoreboard.exe --opengl` lässt sich OpenGL
erzwingen.

**macOS:** ZIP entpacken, `BK-Scoreboard.app` nach „Programme“ ziehen und öffnen. Nach der Warnung unter
Systemeinstellungen > Datenschutz & Sicherheit „Dennoch öffnen“ wählen. Das ist nur einmal nötig.

**Linux:**

```sh
tar -xzf bk-scoreboard-linux-x86_64.tar.gz
./bk-scoreboard/bk-scoreboard
```

**Browser:** [Online-Version](https://cjanne.github.io/bk-scoreboard/) öffnen. Browser erlauben das Vollbild
erst nach dem ersten Tastendruck oder Klick.

Das Programm startet im Vollbild. `F11` schaltet um, mit `--fenster` als Startparameter beginnt es im Fenster.
Der Mauszeiger verschwindet, wenn die Maus 3 Sekunden ruht.

## Erste Partie

1. **NumLock einschalten.**
2. Im Startmenü `1` für 100 Stoß oder `2` für 50 Stoß drücken.
3. Spieler per Ziffer wählen. Mit `+` einen neuen Spieler anlegen, dafür ist einmal die normale Tastatur
   nötig. `0` spielt als „Gast“.
4. Stöße eingeben. Die Uhr startet mit `Enter`, spätestens mit dem ersten Stoß.
5. Nach dem letzten Stoß speichert `Enter` das Ergebnis und zeigt die Auswertung.

## Tastenbelegung

Während der Partie:

| Taste | Wirkung |
|---|---|
| `0`–`9` | Stoß sofort buchen, `0` = Leerstoß |
| `-`, dann Ziffer | Minusstoß; nochmals `-` oder `+` hebt das Vorzeichen auf |
| `,` | letzten Stoß zurücknehmen |
| `/` | beliebigen Stoß korrigieren |
| `Enter` | Uhr starten/anhalten; nach dem letzten Stoß Ergebnis speichern |
| `*` oder `Esc` | Menü: vorzeitig werten, Aufgabe, verwerfen, später fortsetzen |

Der eingegebene Stoß blinkt, erst danach wird der nächste angenommen ([einstellbar](#einstellungen)).
Ein `-` darf schon während des Blinkens gedrückt werden, und `,` nimmt den Stoß jederzeit zurück.
Gehaltene Tasten zählen nur einmal.

In Menüs, Listen und Auswertungen:

| Taste | Wirkung |
|---|---|
| Ziffern | Menüpunkt oder Spieler wählen |
| `8` / `2` | in Listen auf und ab |
| `4` / `6` | Disziplin wechseln |
| `Enter` | öffnen, weiter |
| `/` oder `Esc` | zurück |

Alle Schaltflächen lassen sich auch mit der Maus bedienen.

## Telefon und Tablet

![Zähltafel, Korrektur und Ergebnis auf dem Telefon](docs/telefon.png)

Die [Online-Version](https://cjanne.github.io/bk-scoreboard/) zeigt auf Touch-Geräten von selbst ein Tastenfeld
und passt sich an Hoch- und Querformat an.

- Eine Ziffer bucht den Stoß sofort. Solange er blinkt, sind die Ziffern blass und gesperrt.
- Für einen Minusstoß erst **Minus**, dann die Ziffer antippen.
- **Zurück** nimmt den letzten Stoß zurück.
- Zum Korrigieren den Stoß in der Tabelle antippen und den neuen Wert eingeben, danach **Fertig**.
- Spieler, Partien und Menüpunkte lassen sich direkt antippen.

Unterstützt der Browser es, bleibt der Bildschirm während der Partie an. Die Partien liegen nur in diesem
Browser. Für einen anderen PC in der Rangliste exportieren und dort importieren.

## Einstellungen

Im Startmenü `6` drücken. Mit `8` / `2` die Zeile wählen, mit `4` / `6` den Wert ändern, mit `Enter` die
Vorschau abspielen. Änderungen werden sofort gespeichert.

| Einstellung | Bereich | Standard |
|---|---|---|
| Stoß blinkt | aus, 1- bis 9-mal | 3-mal |
| Dauer je Blinken | 0,4 bis 2,0 Sekunden | 0,8 Sekunden |
| Tastenfeld auf dem Bildschirm | auto, an, aus | auto |
| Animation im Startmenü | aus, nach 5, 10, 20, 30 oder 60 Sekunden | nach 10 Sekunden |
| Ton zur Halbzeit | aus, Gong, Glocke, Dreiklang, Ding-Dong, Fanfare, Pfiff, Hupe | Gong |

Anzahl mal Dauer ergibt die Zeit, nach der der nächste Stoß angenommen wird, im Standard 2,4 Sekunden. Bei
„aus“ gibt es keine Wartezeit.

Die Animation zeigt im Kegelbild des Startmenüs einen von acht zufällig gewählten Stößen, zum Beispiel einen
Langball oder Eckball. Sie läuft einmal je Besuch des Startmenüs. Im Hochformat gibt es kein Kegelbild und
damit keine Animation.

Der Ton zur Halbzeit erklingt nach Stoß 50, nur in der Disziplin 100 Stoß. `Enter` spielt ihn in den
Einstellungen zur Probe ab. Unter Linux wird dafür `pw-play`, `paplay` oder `aplay` gebraucht.

## Die Zähltafel lesen

| Feld | Bedeutung |
|---|---|
| Stoß-Anzahl | gespielte Stöße |
| Punktestand | Summe aller Stöße, Minus abgezogen |
| Prognose | Punkte ÷ gespielte Stöße × Stöße der ganzen Partie, gerundet |
| Halbzeit | Stand nach Stoß 50, bei einer 50er-Partie nach Stoß 25 |
| Aktueller Stoß | zuletzt eingegebener Wert, `x` = Leerstoß |
| Minus | Summe aller Minuspunkte |
| Spieldauer | reine Spielzeit ohne Pausen |

Die Tabelle zeigt je Zeile zehn Stöße. In jedem Feld steht der **laufende Punktestand**, ab 100 nur mit den
letzten zwei Stellen (`08` = 108 oder 208). `x` ist ein Leerstoß, **rot** ein Minusstoß. Das Halbzeitfeld und
die letzten fünf Stöße sind gelb.

## Stoß korrigieren

![Korrektur eines Stoßes](docs/korrektur.png)

1. `/` drücken: Der letzte Stoß ist markiert.
2. Mit `4` `6` `8` `2` zum gewünschten Stoß gehen.
3. `Enter`, dann den neuen Wert eingeben, bei Minus vorher `-`.
4. `,` oder `/` beendet die Korrektur.

Alle folgenden Stände und die Prognose werden neu berechnet. Eine gespeicherte Partie lässt sich in der
Auswertung mit `2` („Bearbeiten“) wieder öffnen; danach mit `Enter` erneut speichern.

## 2 x 50 Stoß auf zwei Tischen

Jeder Tisch hat seinen eigenen PC.

1. **Tisch 1:** `3` für 2 x 50 und `1` für Tisch 1 wählen, 50 Stöße zählen. Am Ende stehen Punkte und Minus
   für die Übergabe groß auf dem Bildschirm.
2. **Tisch 2:** `3` und `2` wählen, denselben Spieler auswählen, Punkte und Minus von Tisch 1 eingeben, jeweils
   mit `Enter`. Es geht mit Stoß 51 weiter, der Übertrag zählt in Ergebnis und Prognose voll mit.

Tisch 2 kennt die Einzelstöße der ersten Hälfte nicht, die Spielanalyse umfasst dort nur die zweite Hälfte.
Für die vollständige Auswertung auf einem PC exportieren und auf dem anderen importieren
([Anleitung](#daten-sichern-und-übertragen)). Die Hälften werden automatisch vereint, wenn

- Name und Verein auf beiden PCs gleich geschrieben sind,
- beide Hälften am selben Tag gespielt wurden,
- Punkte und Minus genau übereinstimmen und
- die Zuordnung eindeutig ist.

Eine einzelne erste Hälfte zählt nicht für die Rangliste.

## Auswertung und Statistik

![Endergebnis mit Spielanalyse](docs/endergebnis.png)

Das **Endergebnis** zeigt, wie oft welcher Wert gespielt wurde, die beste und schwächste Zehnerserie, beide
Hälften im Vergleich, die längste Serie ohne Leerstoß, die Zeit je Stoß sowie den Verlauf von Punktestand und
Prognose. „Minus“ ist oben die Summe der Minuspunkte, in der Spielanalyse die Anzahl der Minusstöße. `1`
öffnet einen Bericht im Browser, der sich drucken oder als PDF sichern lässt.

![Rangliste](docs/rangliste.png)

Die **Rangliste** (Startmenü, `4`) ordnet nach GD, bei Gleichstand nach dem höchsten Einzelergebnis. Der GD ist
hier der Durchschnitt aller gewerteten Partien einer Disziplin. `Enter` öffnet einen Spieler:

![Statistik eines Spielers](docs/spieler.png)

*Alle Namen und Ergebnisse in den Bildern sind erfunden.*

## Daten sichern und übertragen

In der Rangliste (Startmenü, `4`):

| Taste | Wirkung |
|---|---|
| `3` | alle Partien als CSV für Excel speichern |
| `7` | alle abgeschlossenen Partien als JSON exportieren |
| `9` | JSON-Datei importieren |

Ein Import ergänzt nur fehlende Partien. Dieselbe Datei kann mehrfach importiert werden, ohne dass etwas
doppelt erscheint. Ersetzt werden höchstens zwei einzelne Hälften durch genau die 2-x-50-Partie, aus der sie
stammen.

> **Browser-Version:** Die Partien liegen im Speicher des Browsers. Wer die Browserdaten löscht, löscht auch
> die Partien. Bitte regelmäßig mit `7` exportieren.

Die Dateien enthalten Namen und Ergebnisse. Vor dem Weitergeben oder Veröffentlichen bitte das Einverständnis
der Spieler einholen.

## Datenbank

Die Desktop-Programme speichern in einer SQLite-Datei:

| System | Ort |
|---|---|
| Windows | `%APPDATA%\BK-Scoreboard\data\bk-scoreboard.sqlite` |
| macOS | `~/Library/Application Support/BK-Scoreboard/bk-scoreboard.sqlite` |
| Linux | `~/.local/share/bk-scoreboard/bk-scoreboard.sqlite` |

Zum Sichern das Programm beenden und die Datei kopieren.

| Tabelle | Inhalt |
|---|---|
| `spieler` | `id`, `name`, `verein` |
| `partie` | `id`, `spieler_id`, `modus` (`50`, `100`, `2x50`), `teil` (`ganz`, `tisch1`, `tisch2`), `beginn` (Unixzeit in ms), `dauer_ms`, `uebertrag_punkte`, `uebertrag_minus`, `ergebnis`, `minus`, `status` (`offen`, `beendet`, `vorzeitig`, `aufgabe`), `quellen` |
| `stoss` | `partie_id`, `nr`, `wert`, `zeit_ms` (Spielzeit beim Buchen) |

Beispiel für eine eigene Auswertung:

```sql
SELECT s.name, p.modus, count(*) AS partien, avg(p.ergebnis) AS gd, max(p.ergebnis) AS best
FROM partie p JOIN spieler s ON s.id = p.spieler_id
WHERE p.status <> 'offen' AND p.teil <> 'tisch1'
GROUP BY s.id, p.modus
ORDER BY gd DESC;
```

## Was gezählt wird

Grundlage sind die [Spielregeln Billard-Kegeln](https://bk-portal.de/wp-content/uploads/2024/12/Ordnung-Spielregeln_2024.pdf)
des Billardkegelverband e.V., Stand 05-2024. Kurz zusammengefasst:

| Ereignis | Punkte |
|---|---|
| gefallener Kegel | 1 |
| Mittelkegel allein aus dem vollen Bild | 2 |
| erste Karambolage | 1 |
| Passage durch das volle Kegelbild | 1 |
| nichts erzielt | 0 (Leerstoß) |
| Fehler | Ergebnis zählt minus, je nach Fehler mindestens 1, 2 oder 6 |

Den Wert eines Stoßes ermittelt der Schiedsrichter; eingegeben wird das Gesamtergebnis des Stoßes. Eine aus
unvorhersehbaren Gründen beendete Partie wird mit dem erzielten Ergebnis gewertet, eine aufgegebene mit 0.

Dies ist ein privates Projekt und kein offizielles Programm des Verbandes. Verbindlich sind allein dessen Regeln.

## Häufige Fragen

**Die Ziffern tun nichts.** NumLock ist aus, darauf weist die Fußzeile hin. Direkt nach einer Eingabe sind
Ziffern gesperrt, solange der Stoß blinkt.

**Das Programm wurde mitten in der Partie beendet.** Im Startmenü `5` („Fortsetzen“) wählen.

**Ein Spieler erscheint doppelt.** Name oder Verein wurden unterschiedlich geschrieben. Spieler deshalb beim
nächsten Mal aus der Liste wählen.

**Oben steht „Partien werden NICHT dauerhaft gespeichert“.** Die Datenbank lässt sich nicht öffnen. Die Partie
kann gezählt werden, geht beim Beenden aber verloren. Schreibrechte und freien Speicherplatz prüfen.

**Was ist mit dem Zweikampf?** Diese Spielart ist nicht enthalten.

Fehler und Wünsche gern als [Issue](https://github.com/CJanne/bk-scoreboard/issues) melden.

## Für Entwickler

Geschrieben in Rust mit [egui/eframe](https://github.com/emilk/egui). Voraussetzung ist [Rust](https://rustup.rs);
unter Windows zusätzlich die „C++ Build Tools“ von Visual Studio, unter Linux ein C-Compiler
(`build-essential`).

```sh
git clone https://github.com/CJanne/bk-scoreboard.git
cd bk-scoreboard
cargo run --release -- --fenster
cargo test
cargo clippy --all-targets
```

WebAssembly, benötigt [trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
trunk serve --release     # http://127.0.0.1:8080
trunk build --release     # Ergebnis in dist/, braucht einen Webserver
```

| Pfad | Aufgabe |
|---|---|
| `src/spiel.rs` | Zählregeln, Prognose, Korrektur; ohne Oberfläche |
| `src/einstellungen.rs` | Blinken und Eingabesperre |
| `src/statistik.rs` | Auswertung je Partie und Spieler |
| `src/speicher/` | SQLite, Browser-Speicher, Export/Import |
| `src/app.rs` | Ablauf und Tasten |
| `src/ansicht/` | Bildschirme |
| `src/bericht.rs` | druckbarer HTML-Bericht |
| `src/plattform.rs` | Unterschiede zwischen Desktop und Browser |

GitHub Actions testet und baut jeden Stand von `main` für alle Systeme und aktualisiert die Online-Version.
Für ein neues Release `version` in `Cargo.toml` erhöhen, einmal `cargo build` ausführen (aktualisiert
`Cargo.lock`), committen und den passenden Tag pushen:

```sh
git tag v0.1.1
git push origin main v0.1.1
```

## Lizenz

Quellcode: [MIT](LICENSE). Schrift: [Barlow Condensed](https://github.com/jpt/barlow), SIL Open Font License
([`assets/OFL.txt`](assets/OFL.txt)).
