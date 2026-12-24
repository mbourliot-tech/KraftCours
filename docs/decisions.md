# Choix techniques

Pourquoi KraftCours est fait ainsi, et les pièges de SolidCraft déjà rencontrés.

- **Pourquoi pas un plugin** : ses commandes s'exécutent d'un coup, on ne voit pas les gestes ; le pointeur animé
  (`ui.agent_cursor`) et les clics (`ui.click`) ne passent que par le canal de contrôle.
- **Gestes et commandes séparés** : l'appli joue de vrais clics, lentement, puis revient au point de départ et lance
  les commandes exactes. Un bouton déplacé par une mise à jour gêne la démonstration, pas le résultat.
- **Un point de retour par étape** (`edit.checkpoint` et la vue de `ui.camera`) : Précédent et Revoir.
- **Leçons en modules** (`lecons/<dossier>/<leçon>/lecon.json`) : ajoutées ou remplacées sans recompiler. Exercice vérifié par des
  mesures, sans IA. `cargo test` rejoue tout à chaque nouvelle version de SolidCraft.
- **Piège** : SolidCraft ne réutilise pas les numéros après un retour en arrière ; désigner une esquisse par son nom.
- **Leçons de la communauté** : un seul fichier texte, une langue suffit, guide en français et en anglais dans `lecons/`. Une
  leçon reçue ne doit rien risquer : commandes et gestes limités au dessin (`permis` dans `lecon.rs`), jamais de fichier, de
  préférence ni de plugin.
- **Indice** : l'appli compare la pièce de l'élève aux étapes de la leçon et rejoue, dans un autre onglet, la première qui
  manque. Aucune IA, rien à écrire de plus dans la leçon.
- **Vérifier les gestes** : les tests ne jouent que les commandes. Les gestes des 10 leçons ajoutées ont été comparés aux
  commandes, étape par étape, dans SolidCraft 0.71.0 (même historique, même volume).
- **Langues** : les textes de l'appli sont dans `lecons/langues/<code>.json` ; en déposer un ajoute la langue sans recompiler,
  et un texte manquant s'affiche en anglais. À la communauté de faire les autres.
- **Voix** : Julie, de Windows, choisie après écoute de six voix. Écartées : Siwis et Miro (moteur, modèle et
  composant de prononciation à ajouter ; Miro non commerciale), Kokoro (plus lente que la parole).
- **Barre d'outils repliée** : un groupe replié (`collapsed:<onglet>:<groupe>`) cache ses boutons ; l'appli l'ouvre, puis clique.
  Si l'élève a laissé un autre onglet, elle revient à Modèle ou Esquisse.
- **« Récupérer la conception ? »** au démarrage cache la zone de dessin : l'appli répond « Plus tard », rien n'est effacé.
- **Leçons rangées par dossiers**, un seul niveau : `lecons/<dossier>/<leçon>/`, titre et place dans `dossier.json`. Une leçon
  ajoutée en vrac reste lisible, et garde la place de celle qu'elle remplace.
- **« Créer une leçon »** (`releve.rs`) : après chaque étape, l'appli compare `timeline.export_script` avant et après. Ce qui a changé
  est enlevé puis remis à l'identique (`timeline.delete`, `timeline.add`) : SolidCraft refuse de modifier une esquisse d'un bloc, et
  `sketch.replace` renomme les cotes. Une esquisse ouverte est remplacée sans `sketch.finish`, qui jette une esquisse neuve et vide.
  Les gestes viennent des libellés d'annulation, lus par `engine.batch` (seul, `document.inspect` ne les donne pas dans la fenêtre).
- **Fichiers interdits dans une leçon** : `path`, `url` et `file` en texte. Une liste sous `path` désigne des courbes ou des pièces.
- **Outils des sous-menus** : la ligne « Spline › » n'a pas de repère dans SolidCraft ; l'appli ouvre le menu et survole ses lignes
  jusqu'à voir apparaître l'outil. **Forme libre** (esquisse non contrainte) : la leçon créée ne contrôle pas le volume.
- **Brouillon** : `brouillon.json`, à côté de la progression, écrit après chaque changement et effacé quand la leçon est enregistrée ou
  abandonnée. Si l'onglet n'existe plus, la reprise rejoue les commandes gardées et remet la vue de la dernière étape.
- **Petits écrans** : une fenêtre d'outil trop longue ne publie que ses champs visibles ; le pointeur la fait défiler. La bulle d'aide de
  SolidCraft prend les clics et ouvre « Messages » : elle est fermée si elle couvre la cible. L'appli réduit sa hauteur pour laisser voir la
  barre d'outils.
- **Anneau** : les positions données par SolidCraft ne comptent pas son échelle d'interface (`ui_scale`) ; l'appli la lit et l'applique.
- **Installateur** : dans `app`, `cargo tauri build` avec `RUSTFLAGS=--remap-path-prefix=C:\Users\<nom>=~`, sinon le chemin du
  dossier personnel reste écrit dans l'exécutable publié. Français et anglais, sans droits d'administrateur, pas signé.
- **Icône** : l'image entière à partir de 64 pixels ; en dessous, un gros plan du cube et du livre, sinon les cotes brouillent tout.
