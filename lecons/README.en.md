# Writing a lesson for KraftCours

*[Version française](README.md)*

## The easy way: create it in the app

Click **Create a lesson**, give it a title, then for each step:

1. do **a single action** in SolidCraft;
2. write in the app what happens and why;
3. click **Keep the step**. If you made a mistake, **Redo the previous step** puts the part back as it was.

**Go to the exercise** measures the part: these are the checks of the exercise. To ask for other dimensions than the demonstration,
change them in SolidCraft and click **Measure again**. The saved lesson is in the list right away: play it to check it.

The pointer shows the plane, rectangles, circles, lines, splines and dimensions, the extrusion, the revolve and the hole in full. For the other tools it
shows the button, then the result: you can complete `gestes` in the file. A lesson cannot contain an assembly yet.

The draft is kept automatically. If the app or SolidCraft closes, **Back to my lesson** rebuilds the part up to the last step kept;
only what you were doing since then has to be redone.

The rest describes the file, to complete a lesson or write it by hand.

## Writing the file

A lesson is a folder with a single text file, `lecon.json`. No program to write, nothing to rebuild. Field names are in French;
the tables below explain them.

1. In the app, click **Add lessons…**: the folder opens.
2. Copy the example below into `my-lesson/lecon.json`, or start from an existing lesson in this folder.
3. Click **Reload**. The lesson shows up, or the app tells you what is wrong in the file.

An added lesson replaces the one with the same `id`. To share it, send its folder.

## Sorting lessons into folders

A lesson goes into a folder: `formes/my-lesson/lecon.json`. The app shows the lessons folder by folder.

- To add it to an existing folder, use its name: `debuter` (getting started), `formes` (making shapes), `repeter` (repeating) or
  `aller-plus-loin` (going further).
- To create one, name it as you like. A small `dossier.json` inside gives it a title and a position:
  `{"titre": {"en": "Sheet metal", "fr": "Tôlerie"}, "ordre": 50}`. Without it, the app shows the folder name.
- A lesson outside any folder works too: it goes to “Other lessons”.

One level of folders only, and a different `id` for each lesson.

## The smallest possible lesson

```json
{
  "format": 1,
  "id": "my-cylinder",
  "solidcraft": "0.71.0",
  "titre": {"en":"My cylinder"},
  "resume": {"en":"A cylinder in one command."},
  "etapes": [{
    "titre": {"en":"Create the cylinder"},
    "texte": {"en":"A cylinder 20 mm in diameter and 30 mm high."},
    "ou": {"en":"Model tab, “Create” menu, “Cylinder”."},
    "commandes": [{"command": "solid.cylinder", "params": {"diameter": 20, "height": 30}}]
  }],
  "exercice": {
    "enonce": {"en":"Make a cylinder 40 mm in diameter and 10 mm high."},
    "controles": [{"type": "corps", "nombre": 1}, {"type": "dimensions", "valeurs": [40, 40, 10]}]
  }
}
```

## Fields

| Field | Content |
|---|---|
| `format` | always `1` |
| `id` | the folder name, without spaces or accents |
| `solidcraft` | the version you tried it with; the app warns when it differs |
| `auteur`, `ordre` | optional: author (your name or nickname, shown in the list); position in its folder |
| `titre`, `resume` | title and summary, per language: `{"en": "…"}`, `{"fr": "…"}` or both. One language is enough |
| `etapes` | the steps, each with `titre` (title), `texte` (what happens and why), `ou` (where to click), `gestes` (actions, optional), `commandes` (commands) |
| `exercice` | `enonce` (the task), `controles` (checks), and `reussi` (optional), the closing sentence |

One action per step: it is the unit of “Back”, “Replay” and the hint. Texts are read aloud: keep sentences short.

## Commandes: the exact result

These are SolidCraft's own; `solidcraft-cli commands` lists them all with their fields. Sketching, solids, surfaces, sheet metal,
parameters, components, joints, appearance, timeline and view are allowed. Never files.

Without `gestes`, a step just runs its commands: handy to quickly redo what the learner already knows.
Refer to a sketch by name (`"Sketch1"`), never by number.

## Gestes: what the learner sees

The pointer plays them slowly and a ring surrounds each target. The app then goes back to the starting point and runs
`commandes`: a missed action shows, but does not break the lesson.

| Action | Effect |
|---|---|
| `{"cliquer": "toolbar:solid.extrude"}` | clicks a button: `toolbar:` and the command name |
| `{"cliquer": "dialog:Radius"}` | clicks a field of the tool window, by its **English** name; `dialog:ok` confirms |
| `{"cliquer": "dialog:Extents:All"}` | picks from a menu, after a click on `dialog:Extents` |
| `{"cliquer": "timeline:Hole1"}` | clicks a feature in the timeline |
| `{"plan": "XY"}` | clicks an origin plane |
| `{"esquisse": [x, y]}`, `{"point": [x, y, z]}` | clicks that spot of the sketch or the part, in mm |
| `{"tourner": [-45, 35]}` | turns the view (yaw and elevation, in degrees); `[-45, 35]` is the starting view |
| `{"taper": "80"}` | replaces the content of the active field |
| `{"touche": "Enter"}` | `Enter`, `Tab` or `Escape` |

An action can only touch drawing tools: no File menu, no preferences, no plugins. Keep sketches within 40 mm above and below the
origin: further away, they end up under the toolbar.

## Controles: what the app measures

| `type` | Fields |
|---|---|
| `corps` | bodies: `nombre` (count) |
| `dimensions` | `valeurs`: all three, in any order, in mm |
| `trous` | holes: `nombre` (count), `diametre`, `traversant` (through), `centre` (centred), true or false |
| `ecart-des-trous` | `valeur`: distance between the two holes furthest apart |
| `parametres` | `noms`: names created and used by the learner |
| `volume` | `valeur` in mm³, to put last: catches anything forgotten |
| `esquisses-contraintes` | fully constrained sketches |

To find the values, make the part of the exercise yourself and read them with the measure tool.

## Adding a language

**Translating the app**: copy `langues/en.json` to `langues/de.json` (your language code), translate what is to the right of the
colons, keep the words in braces such as `{n}`, and drop it into the `langues` folder opened by “Add lessons…”. After
**Reload**, the language is in the list. A missing text shows in English.

- `nom`: the name of the language in the list;
- `voixPreferee` (optional): the name of a Windows voice, for example `Julie`. Otherwise the app takes the first one for that language.

**Translating a lesson**: copy its folder and add your language next to the others: `{"fr": "…", "en": "…", "de": "…"}`.

## For lessons in this repository

Add `essais.json`: trial parts `{nom, commandes, fautes}`, at least one right (`"fautes": []`) and one wrong. Then
`cargo test` replays every demonstration and every trial with the installed `solidcraft-cli`.

It does not see the actions: watch the lesson on screen. Do it again with each new version of SolidCraft, before changing the
`solidcraft` field.
