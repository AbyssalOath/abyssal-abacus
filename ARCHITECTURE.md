# Architecture

Abyssal Abacus is a Cargo workspace with three crates. All the math lives in
one place; the CLI and GUI are thin front ends on top of it.

```
abyssal-abacus/
├── Cargo.toml                  <- workspace root, lists the three members
├── abyssal_abacus_core/        <- shared math + calculator state, no UI code
│   └── src/lib.rs
├── abyssal_abacus_cli/         <- terminal front end
│   └── src/main.rs
└── abyssal_abacus_gui/         <- retro desktop front end (egui/eframe)
    └── src/main.rs
```

## `abyssal_abacus_core`

Pure logic, no I/O, no UI dependencies. This is what makes it possible for
the CLI and GUI to share one source of truth for arithmetic while looking
and behaving completely differently.

It exposes two independent APIs because the CLI and GUI have different
input models:

- **`evaluate_expr(&str) -> Result<f64, String>`** - a one-shot expression
  parser used by the CLI. It scans a string like `"3+4"` or `"5*-3"` for
  the first "real" operator (`find_operator`), being careful to skip a
  leading `-` or a `-` following another operator (spaces aside), since those
  are sign markers rather than subtraction. It then parses the two operand
  strings as `f64` and applies the operator (`apply_op`). Typographic
  operators (`×`, `÷`, `−`, `–`) are converted to ASCII first.

- **`CalcEngine`** - a small stateful "four-function" calculator engine
  used by the GUI, modeled the way a physical calculator works: it holds
  the string currently on the display, an accumulator, and a pending
  operator. Button/keyboard events (`input_digit`, `input_dot`,
  `input_operator`, `equals`, `backspace`, `toggle_sign`, `percent`,
  `clear`) mutate this state one at a time. Operators are evaluated
  left-to-right with no precedence (`5 + 2 * 3` = `(5+2)*3` = `21`), which
  matches both the reference design and how a physical calculator behaves.
  Pressing a second operator before a number replaces the first one
  (`awaiting_operand` tracks this). `±` before a number shows `-0` and makes
  the number that follows negative.

Both APIs share the same operator semantics: **division and modulo by zero
resolve to `0` instead of returning an error.** This is a deliberate product
decision (see the README), not an oversight, and it's implemented once in
each of `apply_op` and `Op::apply` so the CLI and GUI can't drift apart.

`format_number` is the GUI's display formatter: whole-number results print
without a decimal point (`7` not `7.0`), results of 1e15 or more and below 1e-6
use scientific notation, and other fractions get ten decimals (more after leading
zeros), trimmed of trailing zeros. The CLI uses `format_result`, which is the
same except that whole numbers are written out up to 2^53, or the unrounded `f64`
with `--full-precision`.

The display is rounded, so the engine never calculates from its text once it
shows a result: `result` holds the exact value behind it. That precision would
also expose binary rounding noise (`0.1 + 0.2 - 0.3`), so `calculate` turns a
sum into `0` when what is left is too small to be a real difference.

Overflow is an error ("Too large") in both APIs. In the engine it stays until a
key that starts afresh, because there is no number for other keys to work on.

## `abyssal_abacus_cli`

Two modes, both calling `evaluate_expr`:

- **Interactive REPL** (no args): prints a prompt, reads a line, evaluates
  it, prints the result or an error, and loops. `exit`/`quit`
  (case-insensitive) or EOF (Ctrl-D) end the loop.
- **One-shot mode** (`abyssal-abacus-cli "3 + 4"`): joins all CLI args into
  one string, evaluates it, prints the result, and exits - a non-zero exit
  code on error so it's script-friendly.

Neither mode should ever panic, whatever it is fed. Input is read as bytes and
decoded leniently, and a closed output pipe ends the program quietly.
`tests/cli.rs` runs the real program to check this.

## `abyssal_abacus_gui`

Built on [egui/eframe](https://github.com/emilk/egui), which renders
everything itself (no system GTK/Qt dependency), so the same code produces
the same look on Linux, macOS, and Windows. It wraps a `CalcEngine` and
never touches arithmetic directly - every button press and keystroke turns
into a call into `abyssal_abacus_core`.

Notable implementation details:

- **Custom-drawn window chrome.** Decorations are turned off
  (`with_decorations(false)`) and the app paints its own title bar, so it
  can match the retro black/red theme. Dragging the bar moves the window;
  double-clicking toggles maximize; a hand-drawn grip in the bottom-right
  corner starts an interactive resize for window managers that don't give
  undecorated windows a resize border.
- **Scale-and-center layout.** The whole calculator (screen + keypad) is
  laid out once at a fixed logical size (`dims::CONTENT_W/H`) and then
  scaled and centered as one piece to fit whatever window size the user
  picks, instead of individual widgets repositioning independently. This
  keeps the screen and keypad from drifting apart as the window is resized.
- **The display never clips.** Text is right-aligned, so overflowing would hide
  the leading digits and show a wrong number. `fit_font_size` shrinks it to fit;
  the core keeps it short enough to stay readable (`MAX_DIGITS`, `format_number`).
- **Keyboard and mouse feed the same engine.** `handle_keyboard` translates
  key/text events into the same `CalcEngine` calls that button clicks use
  (`press`), so there is exactly one code path per operation regardless of
  input method. In the GUI `%` is always percent and modulo has its own
  `mod` button (`M` key); in CLI expressions `%` is modulo.

## Why a workspace instead of one crate

Keeping `abyssal_abacus_core` dependency-free means:

- Its test suite (`cargo test -p abyssal_abacus_core`) compiles in a few
  seconds even though the GUI's dependency tree (egui/eframe and
  everything windowing/graphics-related they pull in) is large.
- A future third front end (e.g. a web/WASM build) could reuse
  `CalcEngine` without pulling in either the terminal or desktop UI code.

## CI and releases

`.github/workflows/ci.yml` runs on every push to `master` and every pull request:
format, Clippy with warnings as errors, tests and a build on Linux, Windows and
macOS, plus `cargo audit`. The audit also runs weekly, because new advisories
appear without any change here.

`.github/workflows/release.yml` runs when a `vX.Y.Z` tag is pushed:

1. It runs all of `ci.yml`, and checks that the tag matches the version in every
   `Cargo.toml`, that `CHANGELOG.md` has a section for it, and that the version
   isn't already released.
2. It builds the downloads. Linux builds on Ubuntu 22.04 on purpose: a program
   built on a newer system won't start on older ones. Windows has the Visual C++
   runtime built in. The Mac files are universal (Apple Silicon and Intel).
3. One final job publishes everything with checksums, so a failed build can't
   leave a half-finished release. The notes come from `CHANGELOG.md`.

Starting the workflow by hand from the Actions page is a dry run: it builds every
download but publishes nothing.

`release.sh` builds and packages the Linux and Windows files locally, in the same
layout, for trying packaging changes without GitHub.
