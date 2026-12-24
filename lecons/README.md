# Écrire une leçon pour KraftCours

*[English version](README.en.md)*

## Le plus simple : la créer dans l'appli

Cliquez sur **Créer une leçon**, donnez-lui un titre, puis pour chaque étape :

1. faites **une seule action** dans SolidCraft ;
2. écrivez dans l'appli ce qui se passe et pourquoi ;
3. cliquez sur **Garder l'étape**. En cas d'erreur, **Refaire l'étape d'avant** remet la pièce comme avant.

**Passer à l'exercice** mesure la pièce : ce sont les contrôles de l'exercice. Pour demander d'autres cotes que celles de la
démonstration, changez-les dans SolidCraft et cliquez sur **Mesurer de nouveau**. La leçon enregistrée est aussitôt dans la liste :
jouez-la pour la vérifier.

Le pointeur remontre en entier le plan, les rectangles, cercles, traits, splines et cotes, l'extrusion, la révolution et le perçage. Pour les autres outils,
il montre le bouton, puis le résultat : vous pouvez compléter les `gestes` dans le fichier. Une leçon ne peut pas encore contenir
d'assemblage.

Le brouillon est gardé tout seul. Si l'appli ou SolidCraft se ferme, **Reprendre ma leçon** refait la pièce jusqu'à la dernière étape
gardée ; seul ce que vous faisiez depuis est à refaire.

La suite décrit le fichier, pour compléter une leçon ou l'écrire à la main.

## Écrire le fichier

Une leçon est un dossier avec un seul fichier texte, `lecon.json`. Pas de programme à écrire, rien à recompiler.

1. Dans l'appli, cliquez sur **Ajouter des leçons…** : le dossier s'ouvre.
2. Copiez-y l'exemple ci-dessous dans `ma-lecon/lecon.json`, ou partez d'une leçon existante de ce dossier.
3. Cliquez sur **Relire**. La leçon apparaît, ou l'appli dit ce qui ne va pas dans le fichier.

Une leçon ajoutée remplace celle du même `id`. Pour la partager, envoyez son dossier.

## Ranger les leçons

Une leçon se range dans un dossier : `formes/ma-lecon/lecon.json`. L'appli affiche les leçons dossier par dossier.

- Pour l'ajouter à un dossier existant, reprenez son nom : `debuter`, `formes`, `repeter` ou `aller-plus-loin`.
- Pour en créer un, donnez-lui le nom que vous voulez. Un petit `dossier.json` à l'intérieur lui donne un titre et une place :
  `{"titre": {"fr": "Tôlerie", "en": "Sheet metal"}, "ordre": 50}`. Sans lui, l'appli affiche le nom du dossier.
- Une leçon posée en vrac marche aussi : elle va dans « Autres leçons ».

Un seul niveau de dossiers, et un `id` différent pour chaque leçon.

## La plus petite leçon possible

```json
{
  "format": 1,
  "id": "mon-cylindre",
  "solidcraft": "0.71.0",
  "titre": {"fr":"Mon cylindre"},
  "resume": {"fr":"Un cylindre en une commande."},
  "etapes": [{
    "titre": {"fr":"Créer le cylindre"},
    "texte": {"fr":"Un cylindre de 20 mm de diamètre et de 30 mm de haut."},
    "ou": {"fr":"Onglet Modèle, menu « Créer », « Cylindre »."},
    "commandes": [{"command": "solid.cylinder", "params": {"diameter": 20, "height": 30}}]
  }],
  "exercice": {
    "enonce": {"fr":"Faites un cylindre de 40 mm de diamètre et de 10 mm de haut."},
    "controles": [{"type": "corps", "nombre": 1}, {"type": "dimensions", "valeurs": [40, 40, 10]}]
  }
}
```

## Les champs

| Champ | Contenu |
|---|---|
| `format` | toujours `1` |
| `id` | le nom du dossier, sans espace ni accent |
| `solidcraft` | la version avec laquelle vous l'avez essayée ; l'appli prévient si elle diffère |
| `auteur`, `ordre` | facultatifs : votre nom ou pseudo, affiché dans la liste ; la place dans son dossier |
| `titre`, `resume` | textes par langue : `{"fr": "…"}`, `{"en": "…"}` ou les deux. Une seule langue suffit |
| `etapes` | pour chacune : `titre`, `texte` (ce qui se passe et pourquoi), `ou` (où cliquer), `gestes` (facultatif), `commandes` |
| `exercice` | `enonce`, `controles`, et `reussi` (facultatif), la phrase de fin |

Une action par étape : c'est l'unité de « Précédent », de « Revoir » et de l'indice. Les textes sont lus à voix haute :
faites des phrases courtes.

## Commandes : le résultat exact

Ce sont celles de SolidCraft ; `solidcraft-cli commands` les liste toutes avec leurs champs. Sont permis le dessin, les volumes,
les surfaces, la tôle, les paramètres, les composants, les liaisons, l'apparence, l'historique et la vue. Jamais de fichier.

Sans `gestes`, l'étape lance ses commandes à la suite : pratique pour refaire vite ce que l'élève connaît déjà.
Désignez une esquisse par son nom (`"Sketch1"`), jamais par son numéro.

## Gestes : ce que l'élève voit

Le pointeur les joue lentement et un anneau entoure chaque cible. L'appli revient ensuite au point de départ et lance
`commandes` : un geste raté se voit, mais ne casse pas la leçon.

| Geste | Effet |
|---|---|
| `{"cliquer": "toolbar:solid.extrude"}` | clic sur un bouton : `toolbar:` puis le nom de la commande |
| `{"cliquer": "dialog:Radius"}` | clic sur un champ de la fenêtre d'outil, par son nom **anglais** ; `dialog:ok` la valide |
| `{"cliquer": "dialog:Extents:All"}` | choix dans un menu, après avoir cliqué sur `dialog:Extents` |
| `{"cliquer": "timeline:Hole1"}` | clic sur une fonction dans l'historique |
| `{"plan": "XY"}` | clic sur un plan de l'origine |
| `{"esquisse": [x, y]}`, `{"point": [x, y, z]}` | clic à cet endroit de l'esquisse ou de la pièce, en mm |
| `{"tourner": [-45, 35]}` | tourne la vue (lacet et hauteur, en degrés) ; `[-45, 35]` est la vue de départ |
| `{"taper": "80"}` | remplace le contenu du champ actif |
| `{"touche": "Enter"}` | `Enter`, `Tab` ou `Escape` |

Un geste ne peut toucher qu'aux outils de dessin : ni menu Fichier, ni préférences, ni plugins. Gardez les esquisses à moins
de 40 mm au-dessus et au-dessous de l'origine : plus loin, elles passent sous la barre d'outils.

## Contrôles : ce que l'appli mesure

| `type` | Champs |
|---|---|
| `corps` | `nombre` |
| `dimensions` | `valeurs` : les trois, dans n'importe quel ordre, en mm |
| `trous` | `nombre`, `diametre`, `traversant`, `centre` (vrai ou faux) |
| `ecart-des-trous` | `valeur` : entre les deux trous les plus éloignés |
| `parametres` | `noms` : créés et utilisés par l'élève |
| `volume` | `valeur` en mm³, à mettre en dernier : attrape tout oubli |
| `esquisses-contraintes` | |

Pour trouver les valeurs, faites vous-même la pièce de l'exercice et lisez-les avec l'outil de mesure.

## Ajouter une langue

**Traduire l'appli** : copiez `langues/en.json` en `langues/de.json` (le code de votre langue), traduisez ce qui est à droite des
deux-points, gardez les mots entre accolades comme `{n}`, et déposez-le dans le dossier `langues` ouvert par « Ajouter des
leçons… ». Après **Relire**, la langue est dans la liste. Un texte manquant s'affiche en anglais.

- `nom` : le nom de la langue dans la liste ;
- `voixPreferee` (facultatif) : le nom d'une voix de Windows, par exemple `Julie`. Sinon l'appli prend la première de cette langue.

**Traduire une leçon** : copiez son dossier et ajoutez votre langue à côté des autres : `{"fr": "…", "en": "…", "de": "…"}`.

## Pour les leçons de ce dépôt

Ajoutez `essais.json` : des pièces `{nom, commandes, fautes}`, au moins une juste (`"fautes": []`) et une fausse. Puis
`cargo test` rejoue toutes les démonstrations et tous les essais avec le `solidcraft-cli` installé.

Il ne voit pas les gestes : regardez la leçon à l'écran. À faire aussi à chaque nouvelle version de SolidCraft, avant de changer
le champ `solidcraft`.
