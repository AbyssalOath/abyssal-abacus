//! Terminal front end. Two modes:
//!
//!   abyssal_abacus_cli              -> interactive REPL (type expressions, 'exit' to quit)
//!   abyssal_abacus_cli "3 + 4"       -> one-shot: evaluate and print, then exit
//!
//! Add `--full-precision` to either to print every digit instead of rounding.
//!
//! Both modes call into `abyssal_abacus_core`, the same crate the GUI uses.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

/// How to turn a result into text.
type Format = fn(f64) -> String;

fn main() -> ExitCode {
    // `args_os`, because `args` panics on arguments that aren't valid text.
    // Bad characters become `\u{fffd}` and get the usual "Invalid" message.
    let mut args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();

    // Allowed anywhere, since it can't be part of a sum.
    let count = args.len();
    args.retain(|arg| arg != "--full-precision");
    let format: Format = if args.len() < count {
        |n| n.to_string()
    } else {
        abyssal_abacus_core::format_result
    };

    let result = if args.is_empty() {
        run_repl(format)
    } else {
        run_one_shot(&args.join(" "), format)
    };

    match result {
        Ok(code) => code,
        // Whoever was reading our output has stopped, e.g. `| head -1`. That's
        // normal in a pipeline, so finish quietly.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            print_error(&e.to_string());
            ExitCode::FAILURE
        }
    }
}

/// `eprintln!` panics when stderr is closed; there is nobody to tell then.
fn print_error(message: &str) {
    let _ = writeln!(io::stderr(), "Error: {}", message);
}

fn run_one_shot(expr: &str, format: Format) -> io::Result<ExitCode> {
    match abyssal_abacus_core::evaluate_expr(expr) {
        Ok(result) => {
            writeln!(io::stdout(), "{}", format(result))?;
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            print_error(&e);
            Ok(ExitCode::FAILURE)
        }
    }
}

fn run_repl(format: Format) -> io::Result<ExitCode> {
    let mut out = io::stdout();
    let mut stdin = io::stdin().lock();

    writeln!(out, "=== Abyssal Abacus (CLI) ===")?;
    writeln!(out, "Type an expression like 3+4, or 'exit' to quit.")?;

    loop {
        write!(out, "> ")?;
        out.flush()?;

        // Read bytes, not a `String`: one stray character that isn't valid
        // text should be an error for that line, not the end of the session.
        let mut line = Vec::new();
        if stdin.read_until(b'\n', &mut line)? == 0 {
            // EOF, e.g. Ctrl-D
            writeln!(out)?;
            break;
        }

        let input = String::from_utf8_lossy(&line);
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            writeln!(out, "Goodbye!")?;
            break;
        }

        match abyssal_abacus_core::evaluate_expr(input) {
            Ok(result) => writeln!(out, "{}", format(result))?,
            Err(e) => print_error(&e),
        }
    }

    Ok(ExitCode::SUCCESS)
}
