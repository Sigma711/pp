# Versionshinweise

[PP](README.md) · [English](../../../CHANGELOG.md)

## 0.1.4

### ✨ Neue Funktionen

- **Wörter offline nachschlagen.** PP bringt acht Wörterbücher mit. Weitere kannst du unter **Einstellungen → Wörterbücher** hinzufügen oder entfernen. PP übersetzt die gefundenen Bedeutungen auf deinem Mac in die gewählte Sprache.
- **Beim Diktieren mitlesen.** Ein schwebendes Fenster zeigt den erkannten Text und im Übersetzungsmodus eine Vorschau der Übersetzung. Die optionale Tastenkombination **Einfügen und Diktat beenden** findest du in den Einstellungen.
- **Das Übersetzungsmodell separat aktualisieren.** Wenn ein Modell-Update verfügbar ist, kannst du es unter **Über PP → Modell** herunterladen. PP prüft die Signatur der Update-Informationen und die heruntergeladene Datei. Danach verwendet PP das Modell für die nächste Übersetzung.

### 🛠 Verbesserungen

- Unter „Über PP“ steht die Downloadgröße neben der verfügbaren App-Version.
- Wenn du PP über die Einstellungen deinstallierst, werden auch heruntergeladene Modelle und Wörterbücher entfernt.

### 🩹 Fehlerbehebungen

- Beim Beenden eines übersetzten Diktats verwendet PP den endgültigen Text, auch wenn die Vorschau noch nicht auf dem neuesten Stand ist.

## 0.1.3

### ✨ Neue Funktionen

- Vor dem Download eines Updates prüft PP, ob es die installierte App findet und in ihren Ordner schreiben kann.

### 🛠 Verbesserungen

- Wenn ein Update fehlschlägt, meldet PP, ob es die App nicht finden, die Installation nicht vorbereiten, das Update nicht überprüfen oder die App nicht ersetzen konnte. Die Meldung sagt dir auch, was du als Nächstes versuchen kannst.
- PP wird jetzt mit einem festen selbstsignierten Zertifikat ausgeliefert. Beim Update einer selbstsignierten Kopie prüft PP, ob das Update dasselbe Zertifikat verwendet.

### 🩹 Fehlerbehebungen

- Wenn macOS PP von einem temporären Speicherort aus startet, prüft PP jetzt das Übersetzungsmodell der installierten App. Stimmt es mit dem Modell der neuen Version überein, kann PP das kleinere Update verwenden.

Wenn du eine Version mit Ad-hoc-Signatur aktualisierst, kann macOS dich erneut um Berechtigungen bitten.

## 0.1.2

### ✨ Neue Funktionen

- Unter **Einstellungen → Allgemein** kannst du getrennte systemweite Kurzbefehle für die Übersetzung von markiertem Text und Zwischenablage festlegen. Beide sind optional.
- Wenn das Übersetzungsmodell auf deinem Mac zur neuen Version passt, kann PP ein kleineres Update laden. Versionen bis 0.1.1 laden weiterhin die vollständige ZIP-Datei.

### 🛠 Verbesserungen

- Die Einstellungen sind jetzt in Allgemein, Übersetzung, Diktat, Berechtigungen und Updates gegliedert. Unter Übersetzung kannst du eine feste Zielsprache wählen oder Sprachregeln verwenden.
- Dokumentation und Versionshinweise gibt es in allen 13 Oberflächensprachen.
- Release-Builds können mit derselben Developer ID signiert werden, damit macOS spätere Updates leichter erkennt. Beim Wechsel von einer Ad-hoc-Signatur musst du Berechtigungen möglicherweise erneut erteilen.
- Häufige Aktionen stehen direkt im Katzenmenü. Änderungen an deinen Vorgaben nimmst du in den Einstellungen vor.

### 🩹 Fehlerbehebungen

- Das Update in der App ersetzt PP am bisherigen Installationsort. Nach erfolgreichem Wechsel zur neuen Version wird die alte App entfernt.
- F5 erkennt mehrzeilige Editoren, die Text über Feldwert und Auswahl ersetzen können. Wenn direktes Einfügen nicht möglich ist, wähle im Katzenmenü **Nicht eingefügten Text kopieren**.
- Wenn macOS den Fokus nicht meldet, findet F5 das Eingabefeld über die aktive App. Die Diktateingabe in einfachen WebKit-Textbereichen wurde korrigiert.

## 0.1.1

### ✨ Neue Funktionen

- **Markierten Text übersetzen.** Verwende das Katzenmenü, einen eigenen Kurzbefehl oder in unterstützten Apps **Dienste → Mit PP übersetzen**. Der Inhalt der Zwischenablage bleibt erhalten.
- **Mehrere Übersetzungen offen halten.** Hefte Karten nebeneinander an, verschiebe sie oder schließe alle auf einmal im Katzenmenü.
- **Sprachpaare wählen.** Der Automatikmodus übersetzt Chinesisch ins Englische und andere Sprachen ins Chinesische. Standardregeln und Ausnahmen lassen sich in den Einstellungen festlegen.
- **Erscheinungsbild wählen.** PP kann dem System folgen oder alle Fenster hell beziehungsweise dunkel anzeigen.
- **13 Oberflächensprachen.** Neu sind Portugiesisch, Deutsch, Russisch, Arabisch, Persisch, Indonesisch, Japanisch und Koreanisch. Arabisch und Persisch werden von rechts nach links angezeigt.
- **Updates verwalten.** „Über PP“ zeigt installierte Version, Versionshinweise und Updatefortschritt. In den Einstellungen kannst du den Zeitpunkt der täglichen Prüfung ändern oder die Prüfung ausschalten. Auch automatisch geladene Updates brauchen eine Bestätigung zur Installation.

### 🛠 Verbesserungen

- Die Katze in der Menüleiste zeigt den Diktatmodus mit Schnurrhaaren an und lächelt während der Aufnahme.
- Übersetzungsbefehle sind direkt im Menü zu finden. Die Einstellungen bündeln Sprachregeln, den Kurzbefehl für markierten Text, Anmeldung und Updates.
- Lange Originaltexte stehen über der Übersetzung. Klappe die zweizeilige Vorschau auf, um den ganzen Text zu lesen.

### 🩹 Fehlerbehebungen

- Mehrere Starts verwenden dieselbe Hauptinstanz.
- Die Anzeige der Wörterbuchdefinitionen behält ihre Größe, während die lokale Übersetzung lädt.
- Das Nachschlagen verbindet sich erneut, wenn eine frisch gestartete App zunächst Benachrichtigungen ablehnt, und wartet auf langsam ladende Wörterbücher. Eine ganze Auswahl wird nicht mehr wie ein einzelnes Wort übersetzt.
- Angeheftete Ergebnisse bleiben beim erneuten Nachschlagen oder Diktieren geöffnet.

## 0.1.0

**Erste öffentliche Version** · Apple-Chip · macOS 27 oder neuer · Kein Konto nötig

[**PP für Mac laden ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Installationsanleitung](https://github.com/Sigma711/pp#install-in-three-steps)

Öffne die DMG-Datei, zieh **PP** in den Ordner **Programme** und starte es dort. Die Katze erscheint in der Menüleiste. Das Übersetzungsmodell ist in der App enthalten. Dieser Build ist ad hoc signiert und wurde von Apple nicht notarisiert.

### ✨ Neue Funktionen

- **Bei Bedarf übersetzen.** Nutze „Nachschlagen“ oder übersetze kopierten Text. Es gibt 102 Optionen für Sprachen und Schriftsysteme.
- **Ergebnis anheften.** Die Übersetzung bleibt beim App-Wechsel sichtbar. Zeige mit der Maus auf einen langen Text, um seine verschiebbare Bildlaufleiste einzublenden.
- **Mit F5 diktieren.** Drücke F5 zum Starten und erneut zum Einfügen. Bei Bedarf kannst du den erkannten Text vorher übersetzen.
- **Sprache der Oberfläche wählen.** Verfügbar sind Englisch, vereinfachtes und traditionelles Chinesisch, Spanisch und Französisch.
- **Aus dem Katzenmenü aktualisieren.** Suche nach neuen Versionen, lies die Versionshinweise und wähle, wann PP das Update lädt und neu startet.

### 🛠 Verbesserungen

- **Besser lesbare Einträge.** Nummerierte Bedeutungen beginnen in einer eigenen Zeile. Aussprachen stehen bei den zugehörigen Übersetzungen.
- **Längere Texte übersetzen.** Jeder Abschnitt kann einen kurzen Auszug aus früheren Übersetzungen als Kontext nutzen. Ist die Option aus, werden die Abschnitte unabhängig übersetzt.
- **Einfachere Einrichtung.** Öffne die Bedienungshilfen direkt aus dem Menü. Wenn du den Zugriff innerhalb von zwei Minuten erlaubst, verbindet sich PP erneut.
- **Weniger Speicher im Leerlauf.** Der Übersetzungsprozess endet nach jedem Abschnitt.

### 🩹 Fehlerbehebungen

Diese Probleme traten bei der Entwicklung vor der ersten öffentlichen Version auf.

- Schließt du ein Ergebnis, wird die laufende Übersetzung abgebrochen. Eine alte Übersetzung kann die Karte dadurch nicht erneut öffnen.
- Eine geänderte Textauswahl stoppt das Einfügen. Du kannst den Text über das Menü wieder abrufen.
- Sperren der Tastaturbelegung werden auch freigegeben, wenn ein anderer Prozess vorübergehend einen duplizierten Dateideskriptor hält.
- Beim Überschreiben einer älteren App bleiben keine alten Dateien zurück, die die Signatur ungültig machen.
