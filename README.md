![KraftCours](docs/images/logo.jpg)

*[English version](README.en.md)*

**Apprendre [SolidCraft](https://github.com/tangency-labs/solidcraft) en regardant faire, puis en faisant.** KraftCours est une petite appli gratuite
qui se place à côté de SolidCraft : un pointeur animé montre chaque geste, une voix l'explique, puis c'est à vous.

**Et vous pouvez créer vos propres leçons, sans programmer**, puis les partager avec tout le monde.

![Démonstration : le pointeur dessine un verre à pied, puis on crée une leçon](docs/images/demo.webp)

**[Voir la vidéo complète, avec le son](docs/videos/KraftCours-fr.mp4)** (1 min 15)

| La liste des leçons | Une leçon | Ce qu'on y fabrique |
|---|---|---|
| ![Liste des leçons](docs/images/lecons.png) | ![Présentation d'une leçon](docs/images/lecon.png) | ![Un verre à pied modélisé dans SolidCraft](docs/images/verre.png) |

- **12 leçons**, de la plaque percée aux paramètres, avec des splines, des révolutions et des répétitions.
- **Un exercice par leçon** : l'appli mesure votre pièce et dit ce qui ne va pas. Un indice vous montre l'étape qui manque.
- **Précédent, Revoir, trois vitesses**, et une voix qui lit les textes.
- **En français et en anglais** ; d'autres langues s'ajoutent avec un simple fichier.
- **Sans compte et sans IA.**

## Créez vos leçons et partagez-les

<img src="docs/images/creer.png" alt="L'écran « Créer une leçon »" width="300" align="right">

Vous connaissez une astuce, un outil, une pièce intéressante ? Faites-en une leçon, directement dans l'appli :

1. Cliquez sur **Créer une leçon** et donnez-lui un titre.
2. Faites une action dans SolidCraft, décrivez-la en une phrase ou deux, puis cliquez sur **Garder l'étape**. Recommencez jusqu'à la fin.
3. Cliquez sur **Passer à l'exercice** : l'appli mesure la pièce et prépare ce qu'elle vérifiera chez l'élève. Enregistrez, c'est prêt.

L'appli relève vos gestes, et le pointeur les rejoue pour l'élève. Pour la plupart des outils courants, il les montre en entier ; pour les
autres, il montre le bouton, puis le résultat.

**Pour la partager** : une leçon est un simple dossier. Envoyez-le à qui vous voulez, ou proposez-le ici dans une *pull request* ou une
[*issue*](../../issues) pour qu'il soit ajouté à l'appli.

**Pour en ajouter une** : cliquez sur **Ajouter des leçons…**, déposez le dossier, puis cliquez sur **Relire**. Une leçon ne peut agir que sur le dessin,
jamais sur vos fichiers.

**Votre langue manque ?** Un seul fichier à traduire suffit pour l'ajouter.

Tout est expliqué dans [le guide des leçons](lecons/README.md).

<br clear="right">

## Installer

Il faut Windows et [SolidCraft](https://github.com/tangency-labs/solidcraft) (essayé avec la version 0.71.0).

1. Téléchargez `KraftCours_…_x64-setup.exe` dans les [versions publiées](../../releases).
2. Lancez-le. L'installateur n'est pas signé : Windows peut afficher « éditeur inconnu ». Cliquez alors sur « Informations complémentaires »,
   puis « Exécuter quand même ».
3. Ouvrez KraftCours et choisissez une leçon.

## Compiler

Avec [Rust](https://rustup.rs) :

```
cargo run --release
cargo test
```

`cargo test` rejoue toutes les leçons et demande `solidcraft-cli`, fourni avec SolidCraft. L'installateur et les choix techniques sont décrits dans
[docs/decisions.md](docs/decisions.md).

## Licence

[MIT](LICENSE), pour l'appli comme pour les leçons.

KraftCours est un projet indépendant et non officiel : il n'est ni fait ni approuvé par les auteurs de SolidCraft.
