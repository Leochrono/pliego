// SPDX-License-Identifier: MIT OR Apache-2.0

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pergamino"))
        .args(args)
        .output()
        .expect("failed to run the pergamino binary")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is not valid UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is not valid UTF-8")
}

#[test]
fn version_flags_print_name_and_version() {
    for flag in ["--version", "-V"] {
        let output = run(&[flag]);

        assert_eq!(output.status.code(), Some(0), "flag: {flag}");
        assert_eq!(
            stdout(&output),
            concat!("pergamino ", env!("CARGO_PKG_VERSION"), "\n"),
            "flag: {flag}"
        );
        assert_eq!(stderr(&output), "", "flag: {flag}");
    }
}

#[test]
fn help_flags_and_no_arguments_print_help() {
    let cases: [&[&str]; 3] = [&["--help"], &["-h"], &[]];

    for args in cases {
        let output = run(args);
        let text = stdout(&output);

        assert_eq!(output.status.code(), Some(0), "args: {args:?}");
        assert!(text.contains("Uso: pergamino"), "args: {args:?}");
        assert!(text.contains("--help"), "args: {args:?}");
        assert!(text.contains("--version"), "args: {args:?}");
        assert_eq!(stderr(&output), "", "args: {args:?}");
    }
}

#[test]
fn unexpected_arguments_fail_with_code_2() {
    // Each case pairs the arguments with the one the error must name.
    let cases: [(&[&str], &str); 4] = [
        (&["--unknown"], "--unknown"),
        (&["file.pdf"], "file.pdf"),
        (&["--version", "extra"], "extra"),
        (&["--help", "extra"], "extra"),
    ];

    for (args, unexpected) in cases {
        let output = run(args);

        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(stdout(&output), "", "args: {args:?}");
        assert!(
            stderr(&output).contains(&format!("'{unexpected}'")),
            "args: {args:?}"
        );
    }
}
