![KraftCours](docs/images/logo.jpg)

*[English version](README.en.md)*

**Apprendre [SolidCraft](https://github.com/tangency-labs/solidcraft) en regardant faire, puis en faisant.** KraftCours est une petite appli gratuite
qui se place à côté de SolidCraft : un pointeur animé montre chaque geste, une voix l'explique, puis c'est à vous.

| La liste des leçons | Une leçon | Ce qu'on y fabrique |
|---|---|---|
| ![Liste des leçons](docs/images/lecons.png) | ![Présentation d'une leçon](docs/images/lecon.png) | ![Un verre à pied modélisé dans SolidCraft](docs/images/verre.png) |

- **12 leçons**, de la plaque percée aux paramètres, avec des splines, des révolutions et des répétitions.
- **Un exercice par leçon** : l'appli mesure votre pièce et dit ce qui ne va pas. Un indice vous montre l'étape qui manque.
- **Précédent, Revoir, trois vitesses**, et une voix qui lit les textes.
- **En français et en anglais** ; d'autres langues s'ajoutent avec un simple fichier.
- **Sans compte et sans IA.**

## Installer

Il faut Windows et [SolidCraft](https://github.com/tangency-labs/solidcraft) (essayé avec la version 0.71.0).

1. Téléchargez `KraftCours_…_x64-setup.exe` dans les [versions publiées](../../releases).
2. Lancez-le. L'installateur n'est pas signé : Windows peut afficher « éditeur inconnu ». Cliquez alors sur « Informations complémentaires »,
   puis « Exécuter quand même ».
3. Ouvrez KraftCours et choisissez une leçon.

## Écrire une leçon

Pas besoin de programmer : cliquez sur **Créer une leçon**, faites la pièce dans SolidCraft et décrivez chaque étape. L'appli relève vos gestes
et écrit la leçon. Pour la partager, proposez son dossier dans une *pull request* ou une *issue*.

Tout est expliqué dans [le guide des leçons](lecons/README.md), y compris comment ajouter une langue.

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
