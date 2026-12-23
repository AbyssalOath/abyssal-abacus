# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions go up by 0.0.1 each release (after 0.1.9 comes 0.2.0).

## [Unreleased]

## [0.1.1] - 2026-12-22

### Added

- GUI: a `mod` button (`M` on the keyboard) for modulo. It takes half the space
  of the old double-wide `=` button.
- GUI: `N` on the keyboard changes the sign, like the `±` button.
- CLI: `×`, `÷`, `−` and `–` work as operators, so pasted sums can be used as is.
- Checks on every push and pull request: format, lint, tests and a build on
  Linux, Windows and macOS, plus a security audit of dependencies.
- Releases include `SHA256SUMS.txt`, and every download includes the license.

### Changed

- **GUI: the keyboard `%` key now means percent**, matching the on-screen button.
  It used to start a modulo; press `M` for that instead. The CLI is unchanged.
- **CLI: results are rounded like the GUI's**, so `0.1+0.2` prints `0.3` instead of
  `0.30000000000000004`, and very large or small results use scientific notation.
  Whole numbers are still written out up to 9,007,199,254,740,992. Scripts that
  need the old output can add `--full-precision`.
- **Mac downloads run on both Apple Silicon and Intel**, and are renamed to
  `abyssal-abacus-macos-universal.dmg` and
  `abyssal-abacus-cli-macos-universal.tar.gz`.
- Archives unpack into their own folder instead of the current one.
- Linux downloads work on older systems (Ubuntu 22.04 and newer).
- Windows downloads no longer need the Visual C++ runtime installed.
- A release is only published if every check and build passes.
- Updated dependencies, which clears a security advisory in `url`.
- Rewrote the README and corrected its file names and Mac instructions.

### Fixed

- **GUI: wrong answer when changing operator.** Pressing a second operator now
  replaces the first, so `5 + × 3 =` gives `15`. It used to give `30`.
- **GUI: long numbers lost their first digits** with no warning. The display now
  shrinks the text to fit, typing stops at 15 digits (the most that can be stored
  exactly), and results of 1,000,000,000,000,000 or more show as `1e15`.
- **GUI: `±` before a number was ignored**, so `5 + ± 3 =` gave `8`. It now gives
  `2`. The screen shows `-0` until you type the number.
- GUI: very small results showed as `0`. `1 / 100000000000 =` now shows `1e-11`.
- GUI: carrying on from a result used the rounded number on screen, so
  `1 / 3 = × 3 =` gave `0.9999999999`. It now gives `1`.
- Results too large to store (over about 1.8 × 10³⁰⁸) are reported as "Too large".
  The GUI treated them as `0` in the next sum, and the CLI printed `inf`. The CLI
  also no longer accepts the words `inf` and `nan` as numbers.
- GUI: typing a digit after percent starts a new number instead of adding to the
  result (`50 % 5` showed `0.55`).
- CLI: pasted text containing characters like `€` or a typographic minus could
  crash the program and end the session. So could input that isn't valid UTF-8,
  and closing the output early (`| head -1`).
- CLI: spaces before a negative number caused an error (`5 * -3`).
- Windows: the desktop app opened a terminal window beside it.
- The Mac CLI download was labeled x86_64 but only ran on Apple Silicon.
- The Mac app reported its version as 1.0.0.

## [0.1.0] - 2026-08-28

Initial release.

The downloads were rebuilt on 2026-09-16 under the same version number, which
added the two changes listed at the end. Released versions are no longer replaced.

### Added

- Shared `abyssal_abacus_core` crate with two arithmetic APIs:
  - `evaluate_expr`, a one-shot text-expression parser (`"3+4"`, `"5*-3"`, ...).
  - `CalcEngine`, a stateful four-function engine for button/keyboard-driven UIs.
- `abyssal_abacus_cli`: an interactive REPL and a one-shot mode
  (`abyssal-abacus-cli "3 + 4"`) for scripting.
- `abyssal_abacus_gui`: a retro black/red desktop calculator built on
  egui/eframe, with full keyboard support, a custom-drawn title bar, and a
  resizable, scale-and-center layout.
- Support for `+ - * / %`, decimals, and negative numbers.
- Division and modulo by zero resolve to `0` instead of erroring.
- GitHub Actions release workflow that builds and publishes Linux, macOS,
  and Windows binaries for both the CLI and GUI on `vX.Y.Z` tags.

### Changed (2026-09-16)

- Corrected the macOS bundle identifier used when packaging the `.app`/`.dmg`.
- Updated documentation to reflect the current GitHub username/repository.

[Unreleased]: https://github.com/AbyssalOath/abyssal-abacus/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/AbyssalOath/abyssal-abacus/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/AbyssalOath/abyssal-abacus/releases/tag/v0.1.0
