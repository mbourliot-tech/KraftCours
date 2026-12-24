![KraftCours](docs/images/logo.jpg)

*[Version française](README.md)*

**Learn [SolidCraft](https://github.com/tangency-labs/solidcraft) by watching, then by doing.** KraftCours is a small free app that sits next to
SolidCraft: an animated pointer shows each action, a voice explains it, then it is your turn.

| The lessons | A lesson | What you make |
|---|---|---|
| ![List of lessons](docs/images/lecons.png) | ![Introduction of a lesson](docs/images/lecon.png) | ![A stem glass modelled in SolidCraft](docs/images/verre.png) |

- **12 lessons**, from a plate with a hole to parameters, with splines, revolves and patterns.
- **One exercise per lesson**: the app measures your part and tells you what is wrong. A hint shows the missing step.
- **Back, Replay, three speeds**, and a voice that reads the texts.
- **In English and French**; more languages can be added with a single file.
- **No account and no AI.**

## Install

You need Windows and [SolidCraft](https://github.com/tangency-labs/solidcraft) (tried with version 0.71.0).

1. Download `KraftCours_…_x64-setup.exe` from the [releases](../../releases).
2. Run it. The installer is not signed: Windows may say “unknown publisher”. Click “More info”, then “Run anyway”.
3. Open KraftCours and pick a lesson.

## Write a lesson

No programming needed: click **Create a lesson**, make the part in SolidCraft and describe each step. The app records your actions and writes
the lesson. To share it, send its folder in a pull request or an issue.

Everything is explained in [the lesson guide](lecons/README.en.md), including how to add a language.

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
