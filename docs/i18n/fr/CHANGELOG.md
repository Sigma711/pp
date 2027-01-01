# Notes de version

[PP](README.md) · [English](../../../CHANGELOG.md)

## 0.1.4

### ✨ Nouveautés

- **Consultez des dictionnaires hors ligne.** PP en inclut huit. Ajoutez ou retirez d’autres dictionnaires dans **Réglages → Dictionnaires**. Sur votre Mac, PP traduit les sens trouvés dans la langue de votre choix.
- **Suivez la dictée pendant que vous parlez.** Une fenêtre flottante affiche la transcription et, en mode traduction, un aperçu de la traduction. Configurez le raccourci facultatif **Insérer le texte et terminer la dictée** dans les réglages.
- **Mettez à jour le modèle de traduction séparément.** Lorsqu’une mise à jour du modèle est disponible, ouvrez **À propos de PP → Modèle** pour la télécharger. PP vérifie la signature des informations de mise à jour et le fichier téléchargé, puis utilise le modèle dès la prochaine traduction.

### 🛠 Améliorations

- La fenêtre « À propos de PP » affiche la taille du téléchargement à côté de la version disponible de l’application.
- Désinstaller PP depuis les réglages supprime aussi les modèles et les dictionnaires téléchargés.

### 🩹 Corrections

- À la fin d’une dictée traduite, PP utilise la transcription définitive même si l’aperçu est encore en cours de mise à jour.

## 0.1.3

### ✨ Nouveautés

- Avant de télécharger une mise à jour, PP vérifie qu’il trouve l’application installée et qu’il peut écrire dans son dossier.

### 🛠 Améliorations

- Si la mise à jour échoue, PP indique s’il n’a pas pu trouver l’application, préparer l’installation, vérifier la mise à jour ou remplacer l’application. Le message précise aussi la marche à suivre.
- PP est désormais distribué avec un certificat autosigné fixe. Lors de la mise à jour d’une copie autosignée, PP vérifie que la mise à jour utilise le même certificat.

### 🩹 Corrections

- Lorsque macOS lance PP depuis un emplacement temporaire, PP vérifie le modèle de traduction de l’application installée. Si le modèle correspond à celui de la nouvelle version, PP peut utiliser la mise à jour la plus légère.

Si vous mettez à jour une version signée ad hoc, macOS peut vous demander d’accorder à nouveau les autorisations.

## 0.1.2

### ✨ Nouveautés

- Dans **Réglages → Général**, attribuez deux raccourcis globaux distincts à la traduction de la sélection et du presse-papiers. Les deux sont facultatifs.
- Si votre Mac possède déjà le modèle de traduction requis, PP peut télécharger une mise à jour plus légère. Les versions jusqu’à 0.1.1 téléchargent toujours le ZIP complet.

### 🛠 Améliorations

- Les réglages sont répartis entre Général, Traduction, Dictée, Autorisations et Mises à jour. La page Traduction permet de fixer la langue cible ou d’appliquer des règles.
- La documentation et les notes de version sont disponibles dans les 13 langues de l’interface.
- Les versions distribuées peuvent être signées avec une même identité Developer ID pour que macOS reconnaisse plus facilement les mises à jour suivantes. En venant d’une version signée ad hoc, il peut être nécessaire d’accorder à nouveau les autorisations.
- Les actions courantes sont accessibles directement dans le menu du chat. Ouvrez Réglages pour modifier vos préférences.

### 🩹 Corrections

- Les mises à jour intégrées remplacent PP à son emplacement actuel et suppriment l’ancienne application une fois le passage à la nouvelle version réussi.
- F5 reconnaît les éditeurs multilignes qui acceptent le remplacement à partir du contenu et de la sélection. Si l’insertion directe est impossible, choisissez **Copier le texte non inséré** dans le menu du chat.
- F5 retrouve le champ actif via l’application lorsque macOS ne le signale pas. La dictée fonctionne aussi dans les zones de texte simples de WebKit.

## 0.1.1

### ✨ Nouveautés

- **Traduire le texte sélectionné.** Utilisez le menu du chat, le raccourci de votre choix ou **Services → Traduire avec PP** dans une app compatible. Le contenu du presse-papiers est conservé.
- **Garder plusieurs traductions ouvertes.** Épinglez les cartes côte à côte, déplacez-les et fermez-les toutes depuis le menu du chat.
- **Choisir les paires de langues.** Le mode automatique traduit le chinois vers l’anglais et les autres langues vers le chinois. Modifiez la règle par défaut et ajoutez des exceptions dans les réglages.
- **Choisir l’apparence.** Suivez l’apparence de votre Mac ou choisissez le mode clair ou sombre pour toutes les fenêtres de PP.
- **13 langues d’interface.** Le portugais, l’allemand, le russe, l’arabe, le persan, l’indonésien, le japonais et le coréen sont disponibles. Les interfaces arabe et persane se lisent de droite à gauche.
- **Gérer les mises à jour.** La fenêtre « À propos de PP » permet de consulter la version installée, les notes de version et la progression de la mise à jour. Les réglages permettent de modifier l’heure de la recherche quotidienne ou de la désactiver. L’installation demande une confirmation, même après un téléchargement automatique.

### 🛠 Améliorations

- Le chat de la barre des menus affiche des moustaches en mode dictée et sourit pendant l’enregistrement.
- Les commandes de traduction sont directement accessibles dans le menu. Les réglages regroupent les règles de langue, le raccourci de sélection, les options d’ouverture de session et les mises à jour.
- Les textes longs restent au-dessus de la traduction. Dépliez l’aperçu de deux lignes pour les lire en entier.

### 🩹 Corrections

- Les ouvertures successives utilisent la même instance principale.
- L’affichage des définitions conserve sa taille pendant le chargement de la traduction locale.
- La recherche se reconnecte si une app qui vient de s’ouvrir refuse d’abord les notifications et attend les dictionnaires lents à charger. Une sélection entière n’est plus traduite comme un seul mot.
- Une nouvelle recherche ou dictée laisse les résultats épinglés ouverts.

## 0.1.0

**Première version publique** · Puce Apple · macOS 27 ou version ultérieure · Aucun compte requis

[**Télécharger PP pour Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Guide d’installation](https://github.com/Sigma711/pp#install-in-three-steps)

Ouvrez le DMG, faites glisser **PP** dans **Applications**, puis ouvrez PP depuis ce dossier. Le chat apparaît dans la barre des menus. L’app inclut son modèle de traduction. Cette version est signée ad hoc et n’a pas été notarisée par Apple.

### ✨ Nouveautés

- **Traduire à la demande.** Utilisez la recherche ou traduisez un passage copié. Vous avez le choix entre 102 options de langues et de systèmes d’écriture.
- **Épingler un résultat.** Gardez la traduction visible en changeant d’app. Survolez un texte long pour afficher une barre de défilement à faire glisser.
- **Dicter avec F5.** Appuyez une fois pour commencer et une seconde fois pour insérer le texte. Vous pouvez le traduire avant de l’insérer.
- **Choisir la langue de l’interface.** Anglais, chinois simplifié, chinois traditionnel, espagnol et français.
- **Mettre à jour depuis le menu du chat.** Recherchez une version, lisez ses notes et choisissez quand télécharger et redémarrer.

### 🛠 Améliorations

- **Des définitions plus lisibles.** Chaque sens numéroté commence sur une nouvelle ligne. Les prononciations sont regroupées avec les traductions correspondantes.
- **Traduction des textes longs.** Chaque section peut s’appuyer sur un court extrait des traductions précédentes. Désactivez cette option pour traduire chaque section indépendamment.
- **Configuration simplifiée.** Ouvrez les réglages d’accessibilité depuis le menu. Si vous autorisez l’accès dans les deux minutes, PP se reconnecte.
- **Moins de mémoire au repos.** Le processus de traduction se ferme après chaque section.

### 🩹 Corrections

Les problèmes suivants ont été corrigés avant la première version publique.

- Fermer un résultat annule les tâches en cours et évite qu’une ancienne traduction rouvre la carte.
- Un changement de sélection empêche l’insertion. Le texte non inséré reste récupérable dans le menu.
- Les verrous du mappage clavier sont libérés, même si un autre processus détient temporairement un descripteur de fichier dupliqué.
- Reconstruire l’app par-dessus une ancienne version ne laisse plus de fichiers qui invalident la signature.
