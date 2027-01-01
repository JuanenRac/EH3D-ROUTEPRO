<!-- =============================================================================
EH3D-ROUTEPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-ROUTEPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-ROUTEPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Eine plattformübergreifende Neuimplementierung des Fräs-Ablaufs der klassischen DOS-Software für Bungard-CCD-Maschinen in Rust, aus HP-GL-Plotdateien, mit einer an das Original angelehnten Textmodus-Oberfläche in acht Sprachen

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** ein Rust-Programm mit einer 80x25-Textoberfläche, das HP-GL-Plotdateien `.PLT`, die Werkzeugtabelle und die Maschinenkonfiguration liest, mehrfach durchlaufende Fräsbahnen plant (Eilgang, Eintauchen, Schnitt, Abheben) und entweder **gegen einen Simulator** (Standard) oder, wenn die Maschinendatei es vorgibt, **an einer echten Maschine** über die serielle Schnittstelle des Rechners, einen USB-Seriell-Adapter oder den EH3D-NODE-BUNGARD ausführt. 250 Tests laufen auf einem Rechner. Das serielle Protokoll, das es mit EH3D-DRILLPRO teilt, wurde an einer echten Bungard CCD MTC erprobt (die Referenzfahrt der drei Achsen und die Bewegungen jeder Achse); **ein vollständiger Fräsauftrag wurde ebenfalls an einer Bungard-CCD-Maschine ausgeführt**. Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter (nur gegen die Konfiguration des Originals geprüft) gelten nicht als erprobt, und auch nichts anderes. Standardmäßig erscheinen die klassischen Bildschirme des MS-DOS-Programms, Zelle für Zelle mit dem Original verglichen; `--modern` startet stattdessen die menügesteuerte Oberfläche. Sie lassen sich mit Tastatur und Maus bedienen, das Fenster kann maximiert werden (der Bildschirm skaliert von 640x400 bis 1080p und mehr), die Konfigurations- und Werkzeugdateien werden in den Dialogen bearbeitet und gespeichert, und die Schaltfläche Info nennt die Bungard-Maschinen CCD und CCD/2 (MTC und ATC unterstützt). Eine Konsolenversion (`routepro-console`) zeigt dieselben Bildschirme im Terminal, mit Tastatur und Maus und ohne Fenstersystem (SSH, Textkonsole, alter PC). Die Pakete jeder Version enthalten die Basiskonfiguration, Zeile für Zeile erklärt, und einen Ordner `examples` von einem Quadrat bis zu hunderttausend Punkten. Bei den ATC-Modellen holt ein Fräsauftrag die Werkzeuge aus der Leiste der Maschinendatei und wechselt sie selbst; das folgt dem Plan und dem Simulator und lief noch nicht an einer echten Maschine.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Programm ist kein Sicherheitssystem. Bei einer echten Verbindung (`connection` in der Maschinendatei) **bewegt Start die Maschine**: Werkzeug herausnehmen, eine Hand am Netzschalter der Maschine halten und `Esc` bereithalten (in den klassischen Ansichten während eines Auftrags zweimal: der erste Druck pausiert nur am Ende der Bahn). Es stoppt den Auftrag und schaltet die Schrittmotortreiber ab: an einer seriellen Schnittstelle sofort, während mit einem USB-Adapter oder einem Knoten der bereits übergebene Teil einer Bewegung noch läuft, was mehrere Sekunden Fräsen sein können. Die Endschalter überwacht die Steuereinheit der Maschine selbst (sie stoppt eine Achse am Schalter von allein); diese Software hat keinen eigenen Not-Aus, und falsche Schrittbytes oder Geschwindigkeiten können das Werkzeug in das Werkstück oder den Tisch fahren oder die Motoren Schritte verlieren lassen. Die Protokollschicht weigert sich, etwas zu bewegen, bevor sie scharf geschaltet wurde, und das Programm schaltet sie scharf, sobald es sich verbindet: Eine echte Verbindung in der Maschinendatei ist die Erklärung des Bedieners, dass die Maschine bereit ist. Das Protokoll stützt sich auf die Aufzeichnung des Originalprogramms in einem Emulator (die Golden-Tests); an einer echten Maschine gelten nur die Referenzfahrt, die Bewegungen jeder Achse und ein vollständiger Fräsauftrag als erprobt. Das Projekt ist unabhängig: Es wird nicht von Bungard Elektronik hergestellt, empfohlen oder unterstützt, und Produktnamen erscheinen nur, um zu sagen, mit welchen Dateiformaten und Maschinen es arbeiten soll.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.3.5` |
| Reifegrad | Gerüst |
| Tests | 250 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Ja, an einer Bungard CCD MTC: die Referenzfahrt, die Bewegungen jeder Achse und ein ganzer Auftrag. Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter gelten nicht als erprobt. Ohne Maschinendatei läuft es im Simulator |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Software | 🟡 | Ein Rust-Programm mit 80x25-Textbildschirm liest HP-GL-Plotdateien, die Werkzeugtabelle und die Maschinendatei, plant mehrstufige Fräsbahnen und führt sie gegen einen Simulator aus, oder auf einer echten Maschine, wenn die Maschinendatei es sagt; der Ordner von EH3D-DRILLPRO muss daneben liegen. |
| Tests | 🟡 | 250 Tests bestehen (`cargo test --workspace`): der HP-GL-Leser, die Bahnplanung und die Bildschirme in allen acht Sprachen; das Protokoll decken die Tests von EH3D-DRILLPRO ab. |
| HP-GL-Leser | 🟡 | Nur `IN`, `SP`, `PU`, `PD`, `PA` und `PR` werden verstanden; jeder andere Befehl wird gezählt und ignoriert, nie fatal. Nur mit kleinen, für die Tests geschriebenen Beispieldateien erprobt. |
| Bahnplanung | 🟡 | Jede Bahn wird für jeden Durchgang zu Eilgang, Eintauchen, Schnitt und Abheben, mit gleichmäßig verteilter Tiefe, und das Werkzeug endet immer an der Oberfläche; nur in Tests und am Simulator geprüft. |
| Echte Hardware | 🟠 | Das serielle Protokoll, das es mit EH3D-DRILLPRO teilt, wurde an einer Bungard CCD MTC erprobt (Referenzlauf und Bewegungen jeder Achse), und ein ganzer Fräsauftrag wurde an einer Bungard-CCD-Maschine ausgeführt. Spindel, Sauger, Werkzeugwechsel, Schritte pro Millimeter und alles andere gelten nicht als erprobt. |
| Betriebssicherheit | 🟡 | `Esc` (in den klassischen Ansichten zweimal) stoppt den Auftrag und schaltet die Schrittmotortreiber ab, an einer seriellen Schnittstelle in einem Bruchteil einer Sekunde, mit einem USB-Adapter oder einem Knoten erst nach bis zu mehreren Sekunden Fräsen, und die Steuereinheit der Maschine überwacht die Endschalter; die Software hat keinen eigenen Not-Halt. |
| Serververbindung | 🟠 | Mit `connection = server` schickt das Programm den Auftrag an EH3D-SERVER und verfolgt dessen Fortschritt; dieser Weg wurde nur gegen den Simulator geübt. |
| Fertige Pakete | 🟡 | Die erste Veröffentlichung enthält Pakete für Windows, Linux und macOS (Apple Silicon und Intel), jeweils mit SHA-256, gebaut vom Release-Workflow. |
| Dokumentation | 🟡 | README in acht Sprachen und die Protokollnotizen mit dem, was noch Hypothese ist; die Anleitung zur Maschinendatei liegt in EH3D-DRILLPRO. |

## 🎯 Überblick

* Die **Dateileser**: HP-GL-Plotdateien `.PLT` (`IN`, `SP`, `PU`, `PD`, `PA`, `PR`; jeder andere Befehl wird gezählt und ignoriert, nie ein Fehler), die Werkzeugtabelle `ROUTEPRO.RTD` (Tiefe, Durchgänge, Vorschübe in XY und Z, Spindeldrehzahl) und die Maschinenkonfiguration `ROUTEPRO.RCF`.
* Der **Bahnplaner**: Jede Bahn wird zu einer Eilbewegung zu ihrem Anfang und dann für jeden Durchgang zu einem Eintauchen, dem Schnitt entlang der Bahn und einem Abheben; die Tiefe wird gleichmäßig auf die Durchgänge verteilt und das Werkzeug endet immer an der Oberfläche.
* Die **Oberfläche**: ein 80x25-Textbildschirm mit CGA-Farben, Menüs, einem Dateidialog und einer Vektoransicht der Bohrungen in einem Fenster. Sie spricht Englisch, Spanisch, Italienisch, Deutsch, Französisch, Portugiesisch, Chinesisch und Japanisch: Die Sprache wählen Sie im Menü oder mit `--lang` beim Start.
* Das **Maschinenprotokoll** (`protocol/`, Crate `eh3d-routepro-protocol`): exportiert die Protokollbibliothek von EH3D-DRILLPRO erneut (Byte-Transport, Bewegungsplanung, Sicherheitssperre) und ergänzt den Fräsplan.
* Der **Simulator**: Der ganze Auftrag läuft ohne Hardware bis zum Ende; die Tests verwenden ihn.
* Die **Maschinen**: die mit einer Steuereinheit an der seriellen Schnittstelle, die die DOS-Software 4.6 nutzte: Bungard CCD MTC und CCD/2 MTC (manueller Werkzeugwechsel; die CCD/2 hat den kleineren Tisch von 325 x 270 mm). Tischgröße und die übrigen Maschinenkonstanten stammen aus der Konfigurationsdatei der Maschine. Erprobt wurde nur eine CCD MTC, und die Ausgänge für Bohrspindel und Staubsaugerschaltung sind noch nicht erprobt. Auch die beiden ATC-Modelle (CCD ATC und CCD/2 ATC, automatischer Werkzeugwechsel) sind abgedeckt, über die Leiste des Werkzeugwechslers in der Maschinendatei; die Werkzeugwechsel folgen einer Aufzeichnung des Originals und liefen noch nicht an einer echten Maschine. Die XL-Modelle und die späteren Maschinen haben eine eigene moderne Steuereinheit und Software und sind nicht abgedeckt.
* Die **Maschinendatei** (`machine.cfg`, von DRILLPRO und ROUTEPRO gemeinsam genutzt): wie der Auftrag zur Maschine gelangt (`demo` Simulator, `rs232` die serielle Schnittstelle des Rechners selbst, `usb` ein USB-Seriell-Adapter oder `node` der EH3D-NODE-BUNGARD über das Netzwerk) und, ein Wert pro Zeile, alles, was an einer echten Maschine abgestimmt wurde: Suchgeschwindigkeiten und Rampen, der Kalibriersprung, die Grenzen der Motoren.
* Die **Referenzfahrt**: Z fährt bis zu seinem Endschalter, dann X und Y, danach ein sanfter Kalibriersprung. Die Steuereinheit meldet „alle drei Achsen in Referenz“ auf der RI-Leitung, die das Programm überwacht; steht die Maschine geparkt, überspringt es die Suchläufe, fährt X und Y 10 mm von ihren Schaltern weg und sucht sie erneut, sodass es ihr Ankommen live sieht.
* **Ruhige Bewegung**: Bewegungen gehen als ein durchgehender Strom hinaus, dessen Bytepositionen die Zeit tragen (ein USB-Adapter liefert die Bytes sonst in Schüben), eine reine Z-Bewegung geht Byte für Byte, und `Esc` bricht einen Auftrag ab und schaltet die Schrittmotortreiber ab (an einer seriellen Schnittstelle in Sekundenbruchteilen; mit einem USB-Adapter oder einem Knoten läuft zuerst das bereits übergebene Stück der Bewegung).
* **Ein Plan auf dem Papier, ohne Maschine** (`routepro-plan DATEI.PLT [--data VERZ] [--lang CODE]`): berechnet, was ein Auftrag mit denselben Bahnen, Stiften, Magazin und Maschinendatei tun würde, die ein Start verwendet, und gibt die Bahnen, die Stifte, die Schritte des Plans, die ausgelassenen Bahnen, wie weit jede Achse fährt, die Zeit, die Prüfungen der Arbeit und das Urteil gegenüber dem Verfahrweg aus. Es wird nichts verbunden oder gesendet. Die Pläne der Beispieldateien sind in `tests/golden/` gespeichert und werden von einem Test verglichen, sodass eine Änderung, die einen Schritt, eine Zeit oder eine Prüfung verschiebt, auffällt.
* **Das Projekt der Suite (`.eh3d`)** (`src/eh3dfile.rs`): `routepro-plan project info FILE.eh3d` zeigt die Ebenen des Auftrags (der Zweig `manufacturing/`, ein `.eh3dproj`-Paket) und die im Projekt abgelegten Pläne und endet mit dem Code 1, wenn sie veraltet sind; `routepro-plan project plan FILE.eh3d [--layer NAME]` plant jede Umriss-Ebene des Auftrags (oder die genannte) und legt jeden Plan nur im Zweig `routepro/` ab, mit einer Kopie der Ebene und dem Inhalt des Zweigs, aus dem sie stammt. Das Fenster und die Terminalversion öffnen eine `.eh3d`-Datei mit der ersten Umriss-Ebene ihres Auftrags, sagen, wie viele es sind und wann die Pläne veraltet sind, und `Strg+S` legt den Plan dieser Ebene ab. Es entsteht keine Datei für die Maschine. Mit erfundenen Dateien ohne Bildschirm getestet; noch von keiner Person ausprobiert. Würde das Speichern eines Plans eine Signatur des Projekts oder seines Zweigs entfernen, fragen die Bildschirme vorher, mit `Nein` als Antwort der Eingabetaste, und schreiben ohne Zustimmung nichts. Ein Projekt, das ein anderes Programm gespeichert hat, seit es geöffnet oder beschrieben wurde, wird nicht überschrieben, auch nicht, wenn es während einer offenen Frage gespeichert wurde: Die Bildschirme sagen es in den acht Sprachen und bieten an, es neu zu lesen, den Plan in einer Kopie unter anderem Namen zu speichern oder zu schließen; `routepro-plan project plan` lehnt es ebenfalls ab.
* **Exit-Codes** (`src/bin/routepro_plan.rs`): `routepro-plan` endet mit `0`, wenn der Lauf gut verlief, mit `1`, wenn eine Prüfung nicht bestanden wurde (veraltete Pläne eines Projekts) oder die Arbeit nicht ausgeführt werden konnte (eine Datei fehlt oder lässt sich nicht lesen), und mit `2`, wenn die Befehlszeile falsch benutzt wurde (eine Option oder ein Befehl, den es nicht gibt, ein fehlender oder ungültiger Wert); welche Prüfung fehlschlug, steht in der Meldung, nicht im Code. `--machines` ist der Befehl der gemeinsamen Befehlszeile von EH3D-DRILLPRO und hat dessen Codes: `1`, wenn die Maschinendatei nicht gelesen werden kann oder der Server nicht antwortet, `2`, wenn die Maschinendatei keinen Server zum Fragen hat.
* Die **Spindel**: standardmäßig die der Steuereinheit selbst (ihre Latch-Bits, bis 60000 U/min); mit `spindle = node` in der Maschinendatei fragt der Auftrag stattdessen beim EH3D-NODE-BUNGARD an (ein Frequenzumrichter an den Ausgängen des Knotens, jede Drehzahl bis zum Maximum des Knotens, bei jedem Stopp angehalten). Mit einem Knoten lesen die Programme außerdem die Lampen der Maschine, sodass jede Achse, die in Referenz kommt, live gesehen wird, ohne die Home-Leitung mitten im Datenstrom zu lesen.
* Die **Serververbindung** (`connection = server` in der Maschinendatei, mit `server_address`, `server_token` und `server_machine`): Statt die Maschine selbst zu steuern, schickt das Programm den Auftrag an den [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER), der ihn mit den Konstanten der Maschine plant, über den Knoten der Maschine ausführt und dem Programm meldet, wie es läuft; das Programm zeigt den Fortschritt und beantwortet die Dialoge wie gewohnt, `Esc` stoppt den Auftrag auf dem Server, und das Schließen des Programms stoppt ihn nicht.
* **Was der Server dem Laufbildschirm hinzufügt:** Ein Auftrag auf dem Server zeigt unter dem Fortschritt die Überschreitungen der Spindel, die der Server gekappt hat (wenn der Spindelschalter der Maschine auf `warn` steht; bei `reject` lehnt der Server den Auftrag ab und sagt warum) und, wenn die Maschine den Knoten eines Bohrkopfs hat, die Drehzahl der Spindel und ihre Temperatur.
* Die **Auftragsarchive, das Offset-Fenster und die Simulation**: ein Auftrag kann in einem ZIP-Archiv liegen (das Fenster Select File geht hinein, und `routepro JOB.ZIP` lädt dessen erste Fräsdatei); der Pfeil neben dem Dateinamen listet die Muster `*.PLT`, `*.ZIP` und `*.*`; die Load-Tasten der Werkzeug- und Konfigurationsfenster wählen die zu ladende Datei; an einer echten Maschine fährt das Offset-Fenster sie in die Referenz, folgt jeder Bewegung des Fensters und fährt sie wieder in die Referenz; und der simulierte Auftrag dauert so lange wie auf der Maschine.
* Die **Töne**: `sound_finish` und `sound_tool_change` in der Maschinendatei sind je off (der Standard), `default` (ein Ton des Programms) oder der Pfad einer eigenen WAV-Datei; der erste spielt, wenn ein Auftrag von selbst endet, der zweite, wenn die Maschine ein Werkzeug verlangt.
* Die **Zeichnungen einer Platine**: neben HP-GL wird eine `.DXF`-Zeichnung (Linien, Polylinien mit Bögen, Bögen und Kreise) oder die Umrissebene einer Gerber-Platine (`.GKO`, `.GM1`, `.GML` oder eine `.GBR`, die sich als Profil ausweist) als Frässpur geladen; die HP-GL-Bögen, -Kreise und die Skalierung (`AA`, `AR`, `CI`, `SC`, `IP`) werden nach dem Sehnenwinkel der Konfiguration in Sehnen zerlegt.
* **Ein Plot, der nicht ganz gelesen werden kann, wird nicht angenommen:** Eine Koordinate, die keine Zahl ist, oder eine ohne Partner lehnt die Datei mit Code, Zeile und Spalte ab; sie wegzulassen würde die folgenden Koordinaten vertauscht paaren und eine andere Bahn fräsen.
* **Mehrere Maschinen und Stationen**: mit `connection = server` listet `routepro --machines` alle Maschinen des Servers, nach Stationen gruppiert, mit dem, was jede tut, ihrem Auftrag und den bereiten Aufträgen (der Server antwortet für alle auf einmal), und `routepro --machine ID` schickt die Aufträge dieses Programms an diese Maschine statt an die der Maschinendatei; die Maschinen laufen gleichzeitig, ein Auftrag auf jeder.
* **Ein Auftrag auf dem Server**: mit `connection = server` wird der Auftrag mit dem Client der Suite gesendet, gestartet und verfolgt; der Bildschirm zählt die Bahnen, die der Server gefräst hat, beantwortet seine Dialoge und `Esc` stoppt ihn (pausieren lässt er sich von hier nicht). `--server-status` fragt den Server nach seinem Zustand. Aus, solange die Maschinendatei es nicht verlangt; nur gegen einen Ersatzserver erprobt.
* **Die im Fenster Konfig. gewählte Verbindung:** eine Auswahlliste mit den fünf Wegen, auf denen der Auftrag die Maschine erreicht (der Simulator, die serielle Schnittstelle, ein USB-Adapter, der EH3D-Knoten und der EH3D-Server), und darunter, was jeder braucht: einen Port, eine Adresse und ein Token, eine Maschine des Servers; das Gewählte wird geprüft, mit OK übernommen und in die Maschinendatei geschrieben, ohne deren übrige Zeilen anzutasten.
* **Ein blinkender Cursor:** der Cursor eines numerischen oder Textfelds, das bearbeitet wird, blinkt (eine halbe Sekunde an, eine halbe Sekunde aus), wie auf den Bildschirmen, denen es folgt.
* **Haltestege für die Außenkontur und fortsetzbare Aufträge:** die geschlossenen Pfade eines Panels werden an den Haltestegen unterbrochen (wie viele pro Seite, wie breit, wo), der Fräser hebt dort ab und die Platinen bleiben bis zum Herausbrechen verbunden; ein Auftrag kann bereits gefräste Pfade auslassen und nach einem Halt weitergehen.
* **Ein Tisch, der nicht eben ist, und gesprochene Hinweise:** mit der Höhenkarte des Tisches folgt der Schnitt seiner Höhe in Stücken von 10 mm, so hält das Werkzeug von einem Ende des Tisches zum anderen dieselbe Tiefe in der Platine (ohne Karte ändert sich nichts); und der Ton für Auftragsende und Werkzeuganforderung kann eine Stimme sein (`sound_finish = voice:es:f`) aus dem Ordner `voices` neben dem Programm, wie in EH3D-DRILLPRO. Eine Karte, die Z an irgendeinem Punkt der Bahnen um mehr als `level_max_lift_mm` der Maschinendatei (Standard 2 mm, 0,1 bis 20) anheben oder absenken würde, wird vor der Planung des Auftrags abgelehnt, mit Angabe des Punktes.
* Ein Auftrag lässt sich pausieren: Er hält nach dem laufenden Pfad mit dem Werkzeug frei über der Platine (`P` in den Menüansichten, `Esc` in den klassischen, dort setzt `Cont.` fort); `pause_spindle = stop` in der Maschinendatei hält auch die Spindel an. Direkt an einer Maschine laufende Aufträge werden in `eh3d-jobs.log` im Datenordner vermerkt (`job_log`, standardmäßig an).
* Mit `cutter_mm` in der Maschinendatei (Fräserdurchmesser, standardmäßig aus) werden geschlossene Konturen außerhalb der Linie und Ausschnitte innerhalb gefräst; passt der Fräser nicht, kreuzt sich ein Pfad selbst oder liegen zwei Konturen näher beieinander als der Fräserdurchmesser, wird der Auftrag abgelehnt.
* **Eine Zusammenfassung vor dem Start und ein Trockenlauf:** bevor ein Auftrag eine echte Maschine bewegt, wird der genaue Plan auf dem Papier verfolgt, so wie die Steuereinheit die Schritte liest, und ein Fenster zeigt, was der Auftrag tut, wie lange er dauert, wie weit jede Achse fährt und was in der Datei falsch aussieht (eine winzige oder weit von der Ecke entfernte Arbeit, größer als der Tisch oder durch einen Maßstab ungleich 1 gestreckt); der Auftrag startet nur nach Bestätigung. Ein Plan, der eine Achse über ihren Verfahrweg hinausführen würde, wird abgelehnt (`dry_run = reject`, Standard) oder nur gemeldet (`warn`). Eingestellt wird das mit `confirm_start`, `dry_run_margin_mm`, `sanity_tiny_mm` und `sanity_far_mm` der Maschinendatei. Die Messung und die Zusammenfassung stammen aus `eh3d-summary` in EH3D-COMMON, sodass jedes Programm dasselbe sagt.
* **Die Demo folgt demselben Plan wie die Maschine:** Die Simulation führt genau die Elemente aus, die an eine echte Maschine gehen (Referenzfahrten, Spindel, Dialoge des Werkzeugwechsels, die Schnitte in der Tiefe der Werkzeugtabelle und eines vermessenen Tisches); sie zeigt also, was die Maschine tun würde. Das Fenster eines Auftrags zeigt, wie viel nach der Zeit der Schritte erledigt ist, die verbleibende Zeit und die fertigen Bahnen, die aus Markierungen stammen, die der Plan selbst trägt.

### 🆚 Das Original und diese Version

Das Original ist das geschlossene MS-DOS-Programm von Bungard, das mit den CCD-Maschinen fräst. Diese Version ist neu geschrieben, nach Aufzeichnungen dessen, was das Original tut (seine Bildschirme, seine Dateien und was es an die Steuereinheit sendet); Code des Originals ist nicht enthalten. Was gleich ist und was anders:

| Aspekt | Original (MS-DOS) | Diese Version |
|---|---|---|
| Rechner | Nur ein MS-DOS-PC (oder ein Emulator) | Windows, Linux und macOS, 32 und 64 Bit; eine Konsolenversion für SSH und alte PCs |
| Bildschirme | Textmodus 80x25 | Standardmäßig dieselben klassischen Bildschirme, Zelle für Zelle mit dem Original verglichen, mit Maus und einem Fenster, das von 640x400 bis 1080p und mehr skaliert; `--modern` bietet eine menügeführte Oberfläche, EH3D-BUNGARD-GUI eine grafische |
| Sprachen | Die des Programms | Acht: Englisch, Spanisch, Italienisch, Deutsch, Französisch, Portugiesisch, Chinesisch und Japanisch, im Menü oder mit `--lang` umschaltbar |
| Panels | Kopien der Platine auf dem Tisch | Kopien der Platine; die Außenkontur des Panels kann mit Haltestegen gefräst werden (wie viele pro Seite, wie breit und wo), die die Platinen bis zum Herausbrechen halten; ein mittendrin unterbrochener Auftrag kann weitergehen |
| Verbindung zur Maschine | Die serielle Schnittstelle des Rechners zur Steuereinheit | Standardmäßig der Simulator; an einer echten Maschine die serielle Schnittstelle, ein USB-Seriell-Adapter, der EH3D-NODE-BUNGARD im Netz oder der EH3D-SERVER, in einer Auswahlliste im Fenster Config gewählt |
| Zusätze | Keine davon | Ein Simulator, der einen ganzen Auftrag ausführt, Töne für das Auftragsende und die Werkzeuganforderung, mehrere Maschinen gleichzeitig über den Server, ZIP-Auftragsarchive, DXF- und Gerber-Konturen, ein blinkender Cursor und eine Testsuite, die bei jeder Änderung läuft |
| Quelltext und Lizenz | Geschlossen, proprietär | Open Source (GPL-3.0-or-later), in Rust geschrieben |
| Reife | Jahre im Einsatz an echten Maschinen | Viel jünger: Referenzfahrt und Bewegungen jeder Achse wurden an einer Bungard CCD MTC erprobt, und ein ganzer Fräsauftrag wurde an einer Bungard-CCD-Maschine ausgeführt; Spindel, Sauger, Werkzeugwechsel und Schritte pro Millimeter gelten nicht als erprobt |
* **Acht Sprachen:** Textbildschirme, Menüs und Dialoge sprechen Englisch, Spanisch, Italienisch, Deutsch, Französisch, europäisches Portugiesisch, Chinesisch und Japanisch, ebenso die Fehler, die das Programm selbst formuliert (die Einzelheit vom System oder von der Verbindung erscheint, wie sie kommt). Eine Einstellungsdatei mit `pt-br` oder `fr-ca` wird als Portugiesisch bzw. Französisch gelesen; eine mit einer Sprache, die das Programm früher hatte und nicht mehr hat, startet auf Englisch.

## 🧩 Rolle in EH3D

EH3D-ROUTEPRO ist das Fräs-Geschwister von EH3D-DRILLPRO und hängt per Pfad davon ab: Der Ordner `EH3D-DRILLPRO` muss neben diesem liegen. Es verwendet das serielle Protokoll, den Bildschirm und die Sprachunterstützung wieder. Es hängt noch von keinem anderen EH3D-Repository ab. Die Dateien der Maschine (die Bohrdatei, die HP-GL-Datei, die Werkzeugtabellen und die Maschinenkonfiguration) stammen aus dem Crate `eh3d-bungard-formats` von EH3D-COMMON, das ebenfalls daneben liegen muss. Die Plot-Dateien liest der Crate `eh3d-parser-hpgl` von EH3D-CORE-LIBS, das ebenfalls daneben liegen muss.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-ROUTEPRO: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/routepro-01-main.png" alt="Hauptbildschirm des klassischen Programms" width="80%">
</p>

<p align="center"><em>Die Hauptmaske des klassischen Fräsprogramms: Maßstab, Versatz und Beschnitt, die Vektoren des Plots und die Tasten.</em></p>

<p align="center">
  <img src="images/screens/routepro-02-tools.png" alt="Fenster mit den Werkzeugdaten" width="80%">
</p>

<p align="center"><em>Die Werkzeugdaten: die Tiefe, die Durchgänge, die Vorschübe entlang der Bahn und beim Eintauchen und die Spindeldrehzahl jedes Werkzeugs.</em></p>

<p align="center">
  <img src="images/screens/routepro-03-connection.png" alt="Verbindung zur Maschine mit der Liste der möglichen Wege" width="80%">
</p>

<p align="center"><em>Die Verbindung mit der Maschine: der in der Auswahlliste gewählte Weg und was er braucht (hier der EH3D-Server).</em></p>

## 🚀 Schnellstart

Du brauchst eine stabile Rust-Toolchain.

```bash
cargo build --release --features gui
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Starten Sie es mit `run.bat` (Windows) oder `./run.sh` (Linux und macOS); beide bauen das Programm bei Bedarf zuerst. Beide brauchen Rust und den Nachbarordner `EH3D-DRILLPRO`: `run.bat [DATEI.PLT] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`. `--data` ist der Ordner mit `ROUTEPRO.RTD` und `ROUTEPRO.RCF` (Standard: `testdata/`), `--dump` gibt den Bildschirm als einfachen Text aus. Tasten: `Alt` plus der hervorgehobene Buchstabe öffnet ein Menü, Pfeile bewegen, `Enter` bestätigt, `Esc` geht zurück; die Menüleiste ist auch anklickbar. Chinesisch und Japanisch brauchen eine CJK-Schrift unter den Systemschriften. `--connection FILE` verweist auf eine andere Maschinendatei als die Standarddatei (`%APPDATA%\EH3D\machine.cfg` unter Windows, sonst `~/.config/eh3d/machine.cfg`); ohne Maschinendatei läuft das Programm im Simulator. `--modern` startet statt der klassischen Bildschirme die menügesteuerte Oberfläche.

## 🧪 Tests

Die Suite hat 250 Tests (`cargo test --workspace`). Sie prüfen den HP-GL-Leser, die Bahnplanung (Durchgänge, Eintauchen, Schnitt und Abheben), den Frässplan des Protokoll-Crates, die klassischen Bildschirme Zelle für Zelle und die Bildschirme in allen acht Sprachen. Das wiederverwendete Protokoll (Bytes, Bewegung, Sicherheitstor) wird in EH3D-DRILLPRO getestet. Die CI führt außerdem `cargo fmt --check` und `cargo clippy` mit Warnungen als Fehlern aus, und `python -I tools/ci_validate.py` prüft Manifest, Versionen, Changelog und die acht READMEs.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). Releases werden auf GitHub veröffentlicht.

**Fertige Pakete:** Jede Version enthält ein Paket für Windows (zip), Linux (tar.gz) und macOS (Apple Silicon und Intel, tar.gz) mit dem Programm, der Lizenz und dieser README, jeweils mit der SHA-256-Prüfsumme daneben. Sie werden vom Workflow `Release binaries` dieses Repositorys gebaut. Laden Sie eines von der Releases-Seite herunter; unter Linux braucht das Fenster X11 oder Wayland.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-ROUTEPRO" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-ROUTEPRO/
├── src/
│   ├── job.rs                                   HP-GL-Bahnen als Fräsauftrag
│   ├── app.rs texts.rs                          die Anwendung und ihre Texte in acht Sprachen
│   ├── eh3dfile.rs                              .eh3d-Projekt: Auftrag hinein, Pläne heraus
│   ├── bin/                                     routepro, routepro-console und routepro-plan
│   ├── hpgl.rs                                  die Plotdateien, die das Programm schneidet, und die Prüfungen einer Datei vor dem Schnitt
│   ├── offset.rs                                der Weg der Fräsermitte: ein geschlossener Pfad, um den Fräserradius versetzt
│   └── lib.rs                                   die Bibliothek: das HP-GL-Fräs-Frontend für die Bungard-CCD-Maschine
├── protocol/src/
│   ├── route.rs                                 Durchgänge, Eintauchen, Schnitt und Abheben für jede Bahn
│   └── lib.rs                                   exportiert das Protokoll von EH3D-DRILLPRO erneut
├── tests/                                       HP-GL-Lesen, Bahnplanung, die klassischen Bildschirme und die Bildschirme in allen Sprachen
├── docs/                                        die Protokollnotizen, die klassischen Bildschirme
├── testdata/                                    kleine Beispieldateien für die Tests
├── config/                                      die Basiskonfiguration, Zeile für Zeile erklärt
├── examples/                                    Beispiele, von einem Quadrat bis 100000 Punkten
├── tools/                                       CI-Prüfung, README-Prüfung und Bild-Werkzeuge
├── images/                                      Banner, die beiden Bilder und die Screenshots
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── build.sh build.bat                           Build- und Testskripte
├── run.sh run.bat                               starten das Programm
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        das Rust-Paket und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Ein ganzer Fräsauftrag wurde an einer Bungard-CCD-Maschine ausgeführt, und das serielle Protokoll, das es mit EH3D-DRILLPRO teilt, wurde auf einer Bungard CCD MTC erprobt (die Referenzfahrt der drei Achsen und die Bewegungen jeder Achse). Spindel, Staubsauger, Werkzeugwechsel, Schritte pro Millimeter (nur gegen die Konfiguration des Originals geprüft) und alles andere gelten nicht als erprobt.
* Verstanden werden nur die HP-GL-Befehle `IN`, `SP`, `PU`, `PD`, `PA` und `PR`; jeder andere Befehl wird gezählt und ignoriert, nie fatal.
* Der Leser und die Planung wurden nur mit kleinen, für die Tests geschriebenen Beispieldateien erprobt.
* Das Programm braucht den Ordner von EH3D-DRILLPRO neben sich, weil es per Pfad davon abhängt.
* Der Werkzeugwechsler der ATC-Modelle lief noch nicht an einer echten Maschine; die XL-Modelle sind nicht abgedeckt. Chinesisch und Japanisch brauchen eine CJK-Schrift unter den Systemschriften.

**Als Nächstes**

* Die Schritte pro Millimeter, die Spindel, die Sauger-Ausgänge und den Werkzeugwechsel an der Maschine prüfen.
* Den HP-GL-Leser mit Plot-Dateien von echten Platinen erproben.
* HP-GL mit dem gemeinsamen Leser von [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) lesen, wo er geplant ist.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): das Geschwister für das Bohren; dieses Projekt verwendet sein Protokoll, seinen Bildschirm und seine Sprachen
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): die gemeinsamen G-Code- und Excellon-Leser der Suite; HP-GL ist dort geplant
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): der Projektcontainer und die Maschinen-Telemetrietypen der Suite
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD): ein ESP32-S3-Knoten (Ethernet oder WLAN), der im Gehäuse der Maschine sitzt, die Schritte über seine eigene serielle Schnittstelle mit dem Timing ausgibt, das ein USB-Adapter nicht halten kann, die Lampen der Maschine liest und den Spindelantrieb steuert; er hat ein eigenes Web-Panel
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER): das Zentrum der EH3D-Familie: Es nimmt die Aufträge dieses Programms (`connection = server`) und der anderen Clients an und führt sie über den Knoten auf der Maschine aus

## 📚 Dokumentation

* [Protokollnotizen](docs/PROTOCOL.md): was über die Ansteuerung der Steuereinheit bekannt ist (gemeinsam mit EH3D-DRILLPRO) und was noch eine Hypothese ist.
* [Verbindung und Abstimmung](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md): die Maschinendatei, die drei Verbindungen und jeder Wert
* [Die klassischen Bildschirme](docs/CLASSIC.md): wie die Bildschirme des MS-DOS-Programms nachgebaut und geprüft werden
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Hinweise zu Drittanbietern](docs/THIRD_PARTY_NOTICES): die Crates, mit denen das Programm gebaut wird, ihre Lizenzen und Urheberrechtshinweise.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` und `python -I tools/ci_validate.py` aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Beschreibe nicht als auf einer Maschine funktionierend, was nur im Simulator erprobt wurde.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
