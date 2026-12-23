//! Runs the real program, since what these check (exit codes, closed pipes,
//! undecodable input) only exists at the process level.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_abyssal_abacus_cli"));
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

fn repl(input: &[u8]) -> Output {
    let mut child = cli().spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace('\r', "")
}

#[test]
fn one_shot_prints_the_result_or_fails() {
    let ok = cli().args(["3", "+", "4"]).output().unwrap();
    assert_eq!(text(&ok.stdout), "7\n");
    assert_eq!(ok.status.code(), Some(0));

    let bad = cli().arg("bogus").output().unwrap();
    assert_eq!(text(&bad.stdout), "");
    assert!(text(&bad.stderr).starts_with("Error: Invalid expression"));
    assert_eq!(bad.status.code(), Some(1));
}

#[test]
fn results_are_rounded_unless_full_precision_is_asked_for() {
    let run = |args: &[&str]| text(&cli().args(args).output().unwrap().stdout);
    assert_eq!(run(&["0.1+0.2"]), "0.3\n");
    assert_eq!(run(&["2048*1099511627776"]), "2251799813685248\n");
    // Before or after the sum.
    let full = "0.30000000000000004\n";
    assert_eq!(run(&["--full-precision", "0.1+0.2"]), full);
    assert_eq!(run(&["0.1", "+", "0.2", "--full-precision"]), full);

    // On its own it applies to the whole session.
    let mut child = cli().arg("--full-precision").spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"0.1+0.2\n").unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    assert!(text(&out.stdout).contains(full));
}

#[test]
fn session_survives_bad_lines() {
    let out = repl("€5+3\n\n1+1\n−5+3\n".as_bytes());
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stderr), "Error: Invalid number: '€5'\n");
    assert!(text(&out.stdout).ends_with("> > > 2\n> -2\n> \n"));
}

#[test]
fn session_survives_input_that_is_not_utf8() {
    let out = repl(b"\xff+1\n2+2\nEXIT\n3+3\n");
    assert_eq!(out.status.code(), Some(0));
    assert!(text(&out.stderr).starts_with("Error: Invalid number"));
    assert!(text(&out.stdout).ends_with("> > 4\n> Goodbye!\n"));
}

#[test]
fn closed_output_ends_quietly() {
    let mut child = cli().spawn().unwrap();
    drop(child.stdout.take());
    // The program may already be gone by now, so a failed write is fine.
    let _ = child.stdin.take().unwrap().write_all(b"1+1\n");
    let out = child.wait_with_output().unwrap();
    assert_eq!(text(&out.stderr), "");
    assert_eq!(out.status.code(), Some(0));
}

#[cfg(unix)]
#[test]
fn argument_that_is_not_utf8_is_an_error() {
    use std::os::unix::ffi::OsStrExt;
    let arg = std::ffi::OsStr::from_bytes(b"\xff+1");
    let out = cli().arg(arg).output().unwrap();
    assert!(text(&out.stderr).starts_with("Error: Invalid number"));
    assert_eq!(out.status.code(), Some(1));
}
