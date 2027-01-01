# PP · v0.1.3

[English](../../../README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · [Português](../pt/README.md) · **Deutsch** · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [فارسی](../fa/README.md) · [Bahasa](../id/README.md) · [日本語](../ja/README.md) · [한국어](../ko/README.md)

Mit PP übersetzt du Text und diktierst in der App, in der du gerade arbeitest. Das Katzensymbol in der Menüleiste öffnet alle Befehle. Übersetzung und Spracherkennung laufen auf dem Mac. Ein Konto oder API-Schlüssel ist nicht nötig. PP braucht einen Mac mit Apple-Chip und macOS 27 oder neuer. Die App samt Übersetzungsmodell ist etwa 1,4 GB groß.

[PP herunterladen](https://github.com/Sigma711/pp/releases/latest) · [Versionshinweise](CHANGELOG.md)

## Installieren

1. Lade die Datei mit der Endung `.dmg` von der Downloadseite herunter.
2. Öffne sie, ziehe **PP** in **Programme** und wirf das Image im Finder aus.
3. Öffne **PP** aus **Programme**. In der Menüleiste erscheint eine Katze.

PP wird mit einem selbstsignierten Zertifikat ausgeliefert, dem Apple nicht vertraut. Apple hat die App nicht notarisiert. Falls macOS die App blockiert, prüfe die Downloadquelle und folge der [Apple-Anleitung zum Öffnen von Apps](https://support.apple.com/102445).

## Übersetzen

- Markiere Text und wähle im Katzenmenü **Ausgewählten Text übersetzen**. Erteile PP bei Bedarf unter **Einstellungen → Berechtigungen → Zugriff auf Bedienungshilfen erlauben…** den Zugriff. In Apps mit macOS-Diensten geht es auch per Rechtsklick auf die Auswahl über **Dienste → Mit PP übersetzen**.
- Bereits kopierten Text übersetzt du mit **Zwischenablage übersetzen**. Unter **Einstellungen → Allgemein → Tastaturkurzbefehl** kannst du die beiden Kurzbefehle unabhängig voneinander belegen und löschen. Bei der Erstinstallation sind sie unbelegt.
- Wähle unter **Einstellungen → Übersetzung → Zielsprache** eine feste Sprache oder **Sprachregeln anwenden**. So wird standardmäßig Chinesisch ins Englische und alles andere ins Chinesische übersetzt. Du kannst das Standardziel ändern und für einzelne Ausgangssprachen Regeln hinzufügen.
- Hefte eine Karte an, während du einen weiteren Text übersetzt. Schließe Karten mit **×** oder alle zusammen mit **Alle Übersetzungen schließen**.

Ein kräftiger Klick auf ein Wort öffnet die macOS-Nachschlagefunktion. Erscheint nur das Wörterbuch, übersetze die Auswahl. PP teilt lange Texte in Abschnitte. Deaktiviere **Vorherigen Kontext bei langen Texten verwenden**, wenn die Abschnitte unabhängig sind.

## Diktieren und Fehler beheben

- Erlaube unter **Einstellungen → Berechtigungen** den Zugriff auf Bedienungshilfen, Mikrofon und Spracherkennung. Stelle unter **Diktat** die **Diktiersprache** ein. Klicke in ein Textfeld und drücke **F5**, um zu beginnen. Ein zweiter Druck fügt das Ergebnis ein. Mit **Diktat übersetzen** wird der Text vor dem Einfügen übersetzt.
- Wenn die Mikrofontaste das Diktat von macOS startet, wähle unter **Diktat** den Befehl **Mikrofontaste mit F5 belegen…**. PP stellt die ursprüngliche Tastenbelegung beim Beenden wieder her.
- Kann PP Text nicht direkt einfügen, steht im Katzenmenü **Nicht eingefügten Text kopieren** bereit. Prüfe bei Problemen mit markiertem Text die Bedienungshilfen in den Systemeinstellungen und öffne das Katzenmenü erneut. Alternativ kannst du die Zwischenablage übersetzen oder den Dienst verwenden.

## Aktualisieren und deinstallieren

- Unter **Über PP** stehen Version, Versionshinweise und Aktualisierungsstatus. **Einstellungen → Updates** steuert Prüfintervall und automatische Downloads. PP prüft standardmäßig täglich und fragt vor Installation und Neustart nach. Eine Aktualisierung ersetzt PP am ursprünglichen Ort und entfernt nach erfolgreicher Übergabe die alte Kopie. Bis einschließlich 0.1.1 ist einmal ein vollständiger Download nötig. Später kann ein kleineres Paket reichen, wenn das installierte Modell passt.
- **Einstellungen → Allgemein → Bei der Anmeldung öffnen** startet PP beim Anmelden am Mac.
- Mit **Einstellungen → Allgemein → PP deinstallieren → In den Papierkorb legen und Einstellungen löschen** entfernst du die aktuelle Kopie und ihre Einstellungen, deaktivierst den Start bei der Anmeldung und stellst die Tastenbelegung wieder her.

## Datenschutz

PP speichert keinen Übersetzungsverlauf und liest die Zwischenablage nur auf deinen Befehl. Nicht eingefügter diktierter Text bleibt vorübergehend im Arbeitsspeicher. Aktualisierungen verwenden GitHub. Die macOS-Funktion „Nachschlagen“ kann Apple kontaktieren.

---

[Versionshinweise](CHANGELOG.md) · [PP entwickeln und prüfen](testing.md) · [Zu PP beitragen](CONTRIBUTING.md) · [Sicherheitsproblem melden](SECURITY.md) · [Hinweise zu Drittanbietern](THIRD_PARTY.md) · [MIT](../../../LICENSE)
