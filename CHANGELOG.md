# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- GUI: a `mod` button (`M` on the keyboard) for modulo. It takes half the space
  of the old double-wide `=` button.
- Checks on every push and pull request: format, lint, tests and a build on
  Linux, Windows and macOS, plus a security audit of dependencies.
- Releases include `SHA256SUMS.txt`, and every download includes the license.

### Changed

- Corrected the macOS bundle identifier used when packaging the `.app`/`.dmg`.
- Updated documentation to reflect the current GitHub username/repository.
- **Mac downloads run on both Apple Silicon and Intel**, and are renamed to
  `abyssal-abacus-macos-universal.dmg` and
  `abyssal-abacus-cli-macos-universal.tar.gz`.
- Archives unpack into their own folder instead of the current one.
- Linux downloads work on older systems (Ubuntu 22.04 and newer).
- Windows downloads no longer need the Visual C++ runtime installed.
- A release is only published if every check and build passes.
- Updated dependencies, which clears a security advisory in `url`.
- Rewrote the README and corrected its file names and Mac instructions.
- **GUI: the keyboard `%` key now means percent**, matching the on-screen button.
  It used to start a modulo; press `M` for that instead. The CLI is unchanged.

### Fixed

- The Mac CLI download was labeled x86_64 but only ran on Apple Silicon.
- The Mac app reported its version as 1.0.0.
- **GUI: long numbers lost their first digits** with no warning. The display now
  shrinks the text to fit, typing stops at 15 digits (the most that can be stored
  exactly), and results of 1,000,000,000,000,000 or more show as `1e15`.
- **GUI: wrong answer when changing operator.** Pressing a second operator now
  replaces the first, so `5 + × 3 =` gives `15`. It used to give `30`.
- GUI: typing a digit after percent starts a new number instead of adding to the
  result (`50 % 5` showed `0.55`).

## [0.1.0] - 2026-08-28

Initial release.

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

[Unreleased]: https://github.com/AbyssalOath/abyssal-abacus/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/AbyssalOath/abyssal-abacus/releases/tag/v0.1.0
