# PP · v0.1.4

[English](../../../README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [Español](../es/README.md) · **Français** · [Português](../pt/README.md) · [Deutsch](../de/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [فارسی](../fa/README.md) · [Bahasa](../id/README.md) · [日本語](../ja/README.md) · [한국어](../ko/README.md)

Traduisez du texte ou dictez dans votre application habituelle. PP se trouve dans la barre des menus et traite le texte et la voix sur votre Mac. Aucun compte ni clé d’API. Configuration requise : puce Apple et macOS 27 ou version ultérieure. L’application et son modèle de traduction occupent environ 1,4 Go.

[Télécharger PP](https://github.com/Sigma711/pp/releases/latest) · [Notes de version](CHANGELOG.md)

## Installation

1. Téléchargez le fichier `.dmg` depuis la page des versions.
2. Ouvrez-le et faites glisser **PP** dans **Applications**. Éjectez ensuite l’image disque dans le Finder.
3. Ouvrez PP depuis **Applications**. Vous trouverez un chat dans la barre des menus.

PP est distribué avec un certificat autosigné qu’Apple ne considère pas comme fiable. Apple n’a pas notarisé l’application. Si macOS bloque l’ouverture, consultez [le guide d’Apple](https://support.apple.com/102445) et vérifiez l’origine de l’application avant de l’autoriser.

## Traduction

- Sélectionnez un texte, puis choisissez **Traduire la sélection** dans le menu du chat. Au besoin, accordez l’accès dans **Réglages → Autorisations → Autoriser l’accès à l’accessibilité…**. Une application compatible avec les services de macOS permet aussi de faire un clic secondaire sur le texte, puis de choisir **Services → Traduire avec PP**.
- Si vous avez déjà copié le texte, choisissez **Traduire le presse-papiers**. Dans **Réglages → Général → Raccourci clavier**, vous pouvez définir ou effacer séparément les deux raccourcis, qui sont désactivés à l’installation.
- Dans **Réglages → Traduction → Langue cible**, choisissez toujours la même langue ou sélectionnez **Appliquer les règles de langue**. Par défaut, les règles traduisent le chinois vers l’anglais et les autres langues vers le chinois. Vous pouvez changer la langue par défaut ou ajouter une règle pour une langue précise.
- Épinglez une carte pour la conserver pendant une autre traduction. Cliquez sur **×** pour la fermer ou choisissez **Fermer toutes les traductions** dans le menu du chat.

Un clic forcé sur un mot lance la recherche de macOS. Si seul le dictionnaire apparaît, traduisez la sélection. PP découpe les textes longs en passages. Désactivez **Utiliser le contexte des passages précédents** si les passages sont indépendants.

## Dictée et dépannage

- Dans **Réglages → Autorisations**, autorisez l’accessibilité, le micro et la reconnaissance vocale. Dans **Dictée**, sélectionnez votre **Langue de dictée**. Cliquez dans un champ, appuyez sur **F5** pour dicter, puis de nouveau sur **F5** pour insérer le résultat. Activez **Traduire la dictée** pour traduire vos paroles avant de les insérer.
- Le panneau reste ouvert quand vous cliquez ailleurs. Il affiche les corrections en direct et, si elle est activée, la traduction en dessous. Utilisez **×**, **F5** ou le raccourci facultatif **Insérer le texte et terminer la dictée** pour insérer le résultat final. Si le champ actif a changé, copiez le résultat depuis le menu PP. Annulez la dictée pour le supprimer.
- Si la touche lance la dictée de macOS, choisissez **Associer la touche micro à F5…** dans **Dictée**. PP rétablit la touche quand vous quittez l’application.
- Si le texte n’a pas pu être inséré, sélectionnez **Copier le texte non inséré**. Si la traduction d’une sélection échoue, vérifiez l’accès dans Réglages Système, puis ouvrez le menu du chat pour reconnecter PP. Services et traduction du presse-papiers restent disponibles.

## Mises à jour et désinstallation

- La fenêtre **À propos de PP** affiche la version et les mises à jour. Dans **Réglages → Mises à jour**, choisissez la fréquence de vérification et le téléchargement automatique. PP vérifie la disponibilité chaque jour par défaut et demande votre accord avant l’installation et le redémarrage. Après une mise à jour réussie, la nouvelle version occupe le même emplacement et l’ancienne copie est supprimée. La version 0.1.1 et les versions antérieures nécessitent d’abord un téléchargement complet. Les suivantes peuvent télécharger moins de données si le modèle présent correspond.
- Pour démarrer PP à l’ouverture de votre session, activez **Ouvrir à la connexion** dans **Réglages → Général**.
- Dans **Réglages → Général → Désinstaller PP → Placer dans la corbeille et effacer les réglages**, vous pouvez supprimer la copie en cours, ses réglages et le lancement à l’ouverture de session, puis rétablir le fonctionnement de la touche.

## Mises à jour du modèle et notes sur les mots

Lorsqu’une mise à jour du modèle de traduction est disponible, ouvrez **À propos de PP → Modèle** pour la télécharger. PP recherche les mises à jour du modèle au même rythme que celles de l’application et les télécharge à votre demande. PP vérifie la signature des informations de mise à jour et le fichier téléchargé avant d’utiliser le modèle pour la traduction suivante. Si le téléchargement ou la vérification échoue, PP utilise le modèle précédent ou celui fourni avec l’application. Ce dernier fonctionne hors ligne. Désinstaller PP depuis les réglages supprime aussi les modèles et les dictionnaires téléchargés.

PP recherche chaque mot dans le dictionnaire de sa langue d’origine. Les entrées anglaises proviennent d’Open English Wordnet 2026. Celles des autres langues sont tirées de l’édition anglaise du Wiktionnaire, par l’intermédiaire de Kaikki et de Wiktextract. Le modèle local traduit les sens trouvés dans la langue cible de votre choix. La traduction peut manquer de précision. Si nécessaire, PP consulte les autres dictionnaires installés et omet la note en l’absence de résultat.

PP inclut des dictionnaires de chinois, d’anglais, d’espagnol, de français, de portugais, de russe, de japonais et de coréen. Vous pouvez télécharger ou supprimer d’autres dictionnaires dans les **Réglages**. Une fois installés, ils fonctionnent hors ligne, indépendamment du dictionnaire de macOS. La couverture varie selon la langue et le système d’écriture.

Dans les applications compatibles, vous pourrez toujours utiliser la recherche de macOS. Si seul le dictionnaire système s’affiche, essayez **Traduire la sélection**.

## Confidentialité

PP ne conserve pas d’historique et lit le presse-papiers uniquement à votre demande. Le texte dicté qui n’a pas pu être inséré reste provisoirement en mémoire. Les mises à jour passent par GitHub. La recherche intégrée à macOS peut contacter Apple.

---

[Notes de version](CHANGELOG.md) · [Développer et vérifier PP](testing.md) · [Contribuer à PP](CONTRIBUTING.md) · [Signaler une faille](SECURITY.md) · [Mentions relatives aux tiers](THIRD_PARTY.md) · [MIT](../../../LICENSE)
