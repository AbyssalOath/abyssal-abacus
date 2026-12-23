<!-- App icon: when assets/icons/ exists, put this line above the h1:
<p align="center"><img src="assets/icons/abyssal-abacus-icon.png" alt="Abyssal Abacus icon" width="180"></p>
-->

<h1 align="center">Abyssal Abacus</h1>

<p align="center">
  <a href="https://github.com/AbyssalOath/abyssal-abacus/actions/workflows/ci.yml"><img src="https://github.com/AbyssalOath/abyssal-abacus/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/AbyssalOath/abyssal-abacus/releases/latest"><img src="https://img.shields.io/github/v/release/AbyssalOath/abyssal-abacus" alt="Release"></a>
  <img src="https://img.shields.io/badge/status-pre--1.0-orange" alt="Status: pre-1.0">
  <img src="https://img.shields.io/badge/rust-stable-blue" alt="Rust: stable">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License: AGPL-3.0"></a>
</p>

**A calculator with a retro black-and-red face, and a command-line twin.**
Use the desktop app with your mouse or keyboard, or type sums into a terminal.
Both run on the same math engine.

<p align="center">
  <img src="assets/screenshots/main-window.png" alt="The Abyssal Abacus desktop calculator" width="300">
</p>

**Free and open source, for Windows, macOS and Linux.** It works offline: no
account, no network access, nothing extra to install.

## Highlights

**Desktop app**
- Every key works by mouse or keyboard.
- Percent, modulo and sign-change keys.
- Resize the window and the whole calculator scales with it.

**Command line**
- Type sums at a prompt, or pass one as an argument in a script.
- Clear messages for mistakes, and a failing exit code scripts can check.

## Download

Get the file for your system from the
**[latest release](https://github.com/AbyssalOath/abyssal-abacus/releases/latest)**.
The desktop app and the command line are separate, so take only what you want.

| System | Desktop app | Command line |
| --- | --- | --- |
| Windows 10 or 11 (64-bit) | `abyssal-abacus-windows-x86_64.zip` | `abyssal-abacus-cli-windows-x86_64.zip` |
| macOS (Apple Silicon or Intel) | `abyssal-abacus-macos-universal.dmg` | `abyssal-abacus-cli-macos-universal.tar.gz` |
| Linux (64-bit, Ubuntu 22.04 or newer, or similar) | `abyssal-abacus-linux-x86_64.tar.xz` | `abyssal-abacus-cli-linux-x86_64.tar.xz` |

These names and the steps below are for releases after v0.1.0. The Mac files in
v0.1.0 are named differently and only run on Apple Silicon.

### Windows

Unzip the file, open the folder and double-click `abyssal-abacus.exe`. For the
command line, run `.\abyssal-abacus-cli.exe` from PowerShell in that folder.

The app isn't code-signed, so Windows may show "Windows protected your PC" the
first time. Choose **More info**, then **Run anyway**.

### macOS

Open the `.dmg` and drag **Abyssal Abacus** into Applications.

The app isn't notarized by Apple, so the first launch is blocked. Try to open it
once, then go to **System Settings > Privacy & Security**, scroll down and
choose **Open Anyway**. You only need to do this once.

For the command line:

```bash
tar -xzf abyssal-abacus-cli-macos-universal.tar.gz
./abyssal-abacus-cli-macos-universal/abyssal-abacus-cli
```

If macOS blocks it, allow it in the same place.

### Linux

```bash
# Desktop app
tar -xJf abyssal-abacus-linux-x86_64.tar.xz
./abyssal-abacus-linux-x86_64/abyssal-abacus

# Command line
tar -xJf abyssal-abacus-cli-linux-x86_64.tar.xz
./abyssal-abacus-cli-linux-x86_64/abyssal-abacus-cli
```

To run the command line from any folder, install it for everyone:

```bash
sudo install abyssal-abacus-cli-linux-x86_64/abyssal-abacus-cli /usr/local/bin/
```

### Check your download

Each release after v0.1.0 includes `SHA256SUMS.txt`. Put it beside your download
and run `sha256sum -c SHA256SUMS.txt --ignore-missing` (Linux), or compare the
output of `shasum -a 256 <file>` (macOS) or `Get-FileHash <file>` (PowerShell).

## Using the desktop app

| Key | What it does |
| --- | --- |
| `0`-`9`, `.` | Type a number |
| `+` `-` `*` `/` | Add, subtract, multiply, divide |
| `%` | Percent (divides the number on screen by 100) |
| `M` | Modulo (remainder), same as the `mod` button |
| `N` | Change sign, same as the `±` button |
| `Enter` or `=` | Equals |
| `Escape` or `C` | Clear |
| `Backspace` | Delete the last digit |

Press `±` before or after a number to make it negative. Sums run left to right, like a desk calculator:
`5 + 2 × 3 =` gives `21`. Pressed the wrong operator? Just press the right one.

Numbers can be up to 15 digits long. Bigger results use scientific notation:
`1.5e20` means 1.5 × 10²⁰, or 150,000,000,000,000,000,000. Very small ones do too:
`1e-11` is 0.00000000001. The screen rounds long decimals, but the next sum uses
the full value.

If a result is too large to store, the screen says "Too large". Type a number or
press `C` to start again.

Drag the title bar to move the window, drag the bottom-right corner to resize it,
and double-click the title bar to maximize or restore.

## Using the command line

Start it with no arguments for a prompt. Type `exit` or `quit` to leave.

```
> 10.5+2.5
13
> 5*-3
-15
> 10%3
1
> hello
Error: Invalid expression: 'hello'. Use format: a+b, a-b, a*b, a/b, a%b
> exit
Goodbye!
```

Or pass one sum as an argument. Quote it, so the shell doesn't act on `*`:

```bash
abyssal-abacus-cli "3 + 4"    # prints 7
```

An invalid sum prints an error and exits with code 1.

Results are rounded for reading: `0.1+0.2` prints `0.3`. For every digit, add
`--full-precision`, which works at the prompt too:

```bash
abyssal-abacus-cli --full-precision "0.1+0.2"    # prints 0.30000000000000004
```

Sums pasted from documents work too: `×`, `÷`, `−` and `–` are accepted as
operators.

## Good to know

- **Dividing by zero gives `0`**, not an error. So does modulo by zero. This is
  [on purpose](ARCHITECTURE.md#abyssal_abacus_core).
- **`%` differs between the two.** It means percent in the desktop app and modulo
  in the command line.
- **The command line takes two numbers at a time.** `1+2+3` and brackets aren't
  supported yet.

## Building from source

Needs stable [Rust](https://www.rust-lang.org/tools/install). On Linux, the
desktop app also needs `libxkbcommon-dev libx11-dev libgl1-mesa-dev libxcb1-dev`,
or your distro's equivalents.

```bash
git clone https://github.com/AbyssalOath/abyssal-abacus.git
cd abyssal-abacus
cargo run --release -p abyssal_abacus_gui    # desktop app
cargo run --release -p abyssal_abacus_cli    # command line
```

Before sending a change, run what CI runs:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Documentation

| Read this | For |
| --- | --- |
| [ARCHITECTURE.md](ARCHITECTURE.md) | How the code is organized and why |
| [WHAT_TO_TEST.md](WHAT_TO_TEST.md) | The manual checklist used before a release |
| [SECURITY.md](SECURITY.md) | Supported versions and reporting a vulnerability |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |

## License

[AGPL-3.0](LICENSE).

## Support the project

If Abyssal Abacus is useful to you, please consider
[supporting its development on Ko-fi](https://ko-fi.com/abyssaloath).
