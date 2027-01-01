# PP entwickeln und prüfen

[PP](README.md) · [English](../../testing.md)

## Build

Verwende einen Mac mit Apple-Chip und macOS 27 oder neuer, das macOS-27-SDK mit Swift, stabiles Rust mit dem Ziel `aarch64-apple-darwin`, Clippy, rustfmt und Python ab Version 3.9. Der erste Build lädt das etwa 1,35 GB große Übersetzungsmodell und die arm64-Laufzeit und prüft deren SHA-256-Prüfsummen. Lege die App vor der Rechtevergabe an ihrem festen Speicherort ab.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## Automatisierte Prüfungen

`make test` prüft Rust, Swift, Berechtigungen, Tastenkürzel, Sprachressourcen und das AppKit-Layout ohne sichtbares Fenster. `make smoke` baut die App, prüft alle Menüsprachen und übersetzt drei kurze Beispiele. `make verify` übersetzt zusätzlich ein Dokument mit fünf Abschnitten, einmal mit und einmal ohne Kontext. `make format` formatiert den Code.

## Paket und Veröffentlichung

Führe nach `make verify` zuerst `./package.sh` und dann in `dist/release/` den Befehl `shasum -a 256 -c SHA256SUMS` aus. Die Paketierung prüft die Signatur und testet Updates über das vollständige ZIP sowie das Delta-ZIP, das das vorhandene Modell weiterverwendet. Aktualisiere `CHANGELOG.md` und kontrolliere die Release-Notizen mit `./scripts/release-notes.sh v0.1.3` und dem tatsächlichen Tag. Starte den Workflow manuell auf `main`. Trage den Tag und den auf einem Mac mit Apple-Chip geprüften Stand aus `git rev-parse HEAD` als `verified_commit` ein. Der Workflow veröffentlicht dieselben Dateien in GHCR und GitHub Releases.

## Veröffentlichung mit selbstsigniertem Zertifikat

Der Veröffentlichungsworkflow benötigt eine vollständig eingerichtete Signaturmethode. Trage für ein selbstsigniertes Zertifikat den 40-stelligen SHA-1-Fingerabdruck in die öffentliche Actions-Variable `PP_SELF_SIGNED_SHA1` ein. Hinterlege die passwortgeschützte, Base64-kodierte PKCS#12-Identität im Actions-Secret `PP_SELF_SIGNED_P12_BASE64` und ihr Passwort in `PP_SELF_SIGNED_P12_PASSWORD`. Lass die Developer-ID-Einstellungen leer. Fehlende Angaben oder ein abweichender Fingerabdruck brechen die Veröffentlichung ab.

Für einen lokalen Build kannst du `PP_SELF_SIGNED_SHA1` setzen und die passende Identität aus dem Anmeldeschlüsselbund verwenden. Verwende in weiteren Versionen dasselbe Zertifikat und die Bundle-ID `local.lilt.mac`. Prüfe, ob die App ein Update mit demselben Zertifikat annimmt und eines mit einem anderen ablehnt. Apple vertraut dem Zertifikat nicht und hat die App nicht notarisiert. Prüfe beim Umstieg von einem Ad-hoc-Build, ob macOS erneut Berechtigungen anfordert.

## Developer-ID-Signatur

Lege in Actions die Variable `PP_APPLE_TEAM_ID` und die Secrets `PP_DEVELOPER_ID_P12_BASE64` und `PP_DEVELOPER_ID_P12_PASSWORD` an. Der Workflow importiert die Developer-ID-Application-Identität in einen temporären Schlüsselbund auf einem von GitHub gehosteten Runner. Behalte beim Zertifikatswechsel die Team-ID bei. Fehlende Zugangsdaten führen zum Abbruch. Lokale Builds sind standardmäßig ad hoc signiert. Mit `PP_CODESIGN_IDENTITY` und `PP_APPLE_TEAM_ID` kannst du eine vorhandene Identität verwenden. Beim ersten Update von einem Ad-hoc-Build kann macOS erneut nach Berechtigungen fragen.

## Manuelle Prüfung

Prüfe Berechtigungen, F5, Autostart und Updates mit einem separaten macOS-Testkonto. Ersetze in einem mehrzeiligen Editor markierten Text per Diktat und kontrolliere den umgebenden Text und die Zwischenablage. Wechsle während der Aufnahme die Einfügemarke oder verwende einen Editor ohne direkte Einfügefunktion und kopiere das Ergebnis aus dem Menü. Im Passwortfeld bleibt das Mikrofon aus. Prüfe außerdem die systemeigene Nachschlagefunktion in TextEdit und Safari, helle und dunkle Darstellung sowie den Rückgriff auf das vollständige Update.
