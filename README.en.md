![KraftCours](docs/images/logo.jpg)

*[Version française](README.md)*

**Learn [SolidCraft](https://github.com/tangency-labs/solidcraft) by watching, then by doing.** KraftCours is a small free app that sits next to
SolidCraft: an animated pointer shows each action, a voice explains it, then it is your turn.

**And you can create your own lessons, without programming**, then share them with everyone.

![Demo: the pointer draws a stem glass, then a lesson is created](docs/images/demo.en.webp)

**[Watch the full video, with sound](docs/videos/KraftCours-en.mp4)** (1 min 17)

| The lessons | A lesson | What you make |
|---|---|---|
| ![List of lessons](docs/images/lecons.png) | ![Introduction of a lesson](docs/images/lecon.png) | ![A stem glass modelled in SolidCraft](docs/images/verre.png) |

- **12 lessons**, from a plate with a hole to parameters, with splines, revolves and patterns.
- **One exercise per lesson**: the app measures your part and tells you what is wrong. A hint shows the missing step.
- **Back, Replay, three speeds**, and a voice that reads the texts.
- **In English and French**; more languages can be added with a single file.
- **No account and no AI.**

## Create your lessons and share them

<img src="docs/images/creer.en.png" alt="The “Create a lesson” screen" width="300" align="right">

Do you know a trick, a tool, an interesting part? Turn it into a lesson, right in the app:

1. Click **Create a lesson** and give it a title.
2. Do one action in SolidCraft, describe it in a sentence or two, then click **Keep the step**. Repeat until the end.
3. Click **Go to the exercise**: the app measures the part and prepares what it will check for the learner. Save, and it's ready.

The app records your actions, and the pointer replays them for the learner. For most common tools it shows them in full; for the others it
shows the button, then the result.

**To share it**: a lesson is just a folder. Send it to anyone, or propose it here in a pull request or an [issue](../../issues) to have it added to the
app.

**To add one**: click **Add lessons…**, drop the folder there, then click **Reload**. A lesson can only act on the drawing, never on your files.

**Is your language missing?** Translating a single file is enough to add it.

Everything is explained in [the lesson guide](lecons/README.en.md).

<br clear="right">

## Install

You need Windows and [SolidCraft](https://github.com/tangency-labs/solidcraft) (tried with version 0.71.0).

1. Download `KraftCours_…_x64-setup.exe` from the [releases](../../releases).
2. Run it. The installer is not signed: Windows may say “unknown publisher”. Click “More info”, then “Run anyway”.
3. Open KraftCours and pick a lesson.

## Build

With [Rust](https://rustup.rs):

```
cargo run --release
cargo test
```

`cargo test` replays every lesson and needs `solidcraft-cli`, which comes with SolidCraft. The installer and the technical choices are described
in [docs/decisions.md](docs/decisions.md) (in French).

## License

[MIT](LICENSE), for the app and the lessons.

KraftCours is an independent, unofficial project: it is neither made nor endorsed by the authors of SolidCraft.
