# Développer et vérifier PP

[PP](README.md) · [English](../../testing.md)

## Compilation

Utilisez un Mac à puce Apple sous macOS 27 ou ultérieur, le SDK macOS 27 avec Swift, Rust stable pour `aarch64-apple-darwin`, Clippy, rustfmt et Python 3.9 ou ultérieur. La première compilation télécharge le modèle de traduction d’environ 1,35 Go et l’environnement arm64. Leurs sommes SHA-256 sont vérifiées. Placez l’app à son emplacement définitif avant d’accorder les autorisations.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## Tests automatisés

`make test` vérifie le code Rust et Swift, les autorisations, les raccourcis, les ressources de langue et la disposition AppKit hors écran. `make smoke` compile aussi l’app, vérifie toutes les langues du menu et traduit trois courts exemples. `make verify` ajoute la traduction d’un document de cinq sections avec et sans contexte. `make format` applique le formatage du code.

## Préparation et publication

Après `make verify`, lancez `./package.sh`, puis `shasum -a 256 -c SHA256SUMS` dans `dist/release/`. La préparation vérifie la signature et teste la mise à jour depuis le ZIP complet et le ZIP différentiel, qui réutilise le modèle installé. Mettez à jour `CHANGELOG.md` et prévisualisez les notes avec `./scripts/release-notes.sh v0.1.3` en remplaçant la version par le tag prévu. Lancez le workflow manuellement sur `main`, avec le tag et le résultat de `git rev-parse HEAD` comme `verified_commit` après vérification de ce commit sur un Mac à puce Apple. Les mêmes fichiers sont publiés dans GHCR et GitHub Releases.

## Publication avec un certificat autosigné

Le workflow de publication exige une méthode de signature entièrement configurée. Pour choisir un certificat autosigné, renseignez son empreinte SHA-1 de 40 caractères dans la variable publique Actions `PP_SELF_SIGNED_SHA1`. Placez l’identité PKCS#12 protégée par mot de passe et encodée en Base64 dans le secret Actions `PP_SELF_SIGNED_P12_BASE64`, et son mot de passe dans `PP_SELF_SIGNED_P12_PASSWORD`. Laissez les paramètres Developer ID vides. La publication s’arrête si des paramètres manquent ou si l’empreinte diffère.

Pour une compilation locale, définissez `PP_SELF_SIGNED_SHA1` et utilisez l’identité correspondante dans le trousseau de session. Conservez le même certificat et l’identifiant `local.lilt.mac` d’une version à l’autre. Vérifiez que la mise à jour accepte le même certificat et en refuse un autre. Apple ne fait pas confiance à ce certificat et n’a pas notarisé l’application. En passant d’une version signée ad hoc à une version autosignée, vérifiez si macOS redemande des autorisations.

## Signature Developer ID

Définissez la variable Actions `PP_APPLE_TEAM_ID` et les secrets `PP_DEVELOPER_ID_P12_BASE64` et `PP_DEVELOPER_ID_P12_PASSWORD`. Le workflow importe l’identité Developer ID Application dans un trousseau temporaire sur un exécuteur hébergé par GitHub. Conservez l’identifiant de l’équipe lors du renouvellement du certificat. La publication s’arrête si les identifiants manquent. La signature locale est ad hoc par défaut. Pour utiliser une identité existante, définissez `PP_CODESIGN_IDENTITY` et `PP_APPLE_TEAM_ID`. Après la première mise à jour d’une version signée ad hoc, macOS peut redemander les autorisations.

## Vérification manuelle

Utilisez un compte macOS de test pour vérifier les autorisations, F5, l’ouverture à la connexion et la mise à jour. Dictez sur une sélection dans un éditeur multiligne et vérifiez le texte autour de la sélection ainsi que le presse-papiers. Si le curseur a bougé ou si l’éditeur ne permet pas l’insertion directe, récupérez le résultat par le menu. Le microphone doit rester éteint dans un champ de mot de passe. Vérifiez aussi la recherche du système dans TextEdit et Safari, les modes clair et sombre et le recours au ZIP complet quand le modèle diffère.
