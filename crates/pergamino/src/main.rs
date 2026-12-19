// SPDX-License-Identifier: MIT OR Apache-2.0

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
Pergamino: lector, editor y firmador de PDF libre. En desarrollo.

Uso: pergamino [OPCIÓN]

Opciones:
  -h, --help     Muestra esta ayuda
  -V, --version  Muestra la versión";

const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    // `args_os` does not panic on arguments that are not valid Unicode.
    let args: Vec<OsString> = env::args_os().skip(1).collect();

    let unexpected = match args.as_slice() {
        [] => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        [flag] if flag == "--version" || flag == "-V" => {
            println!("pergamino {VERSION}");
            return ExitCode::SUCCESS;
        }
        // A known flag followed by something else: the extra argument is the problem.
        [flag, extra, ..] if is_known_flag(flag) => extra,
        [first, ..] => first,
    };

    eprintln!(
        "error: argumento no reconocido: '{}'\nUsa 'pergamino --help' para ver la ayuda.",
        unexpected.to_string_lossy()
    );
    ExitCode::from(USAGE_ERROR)
}

fn is_known_flag(arg: &OsString) -> bool {
    arg == "--help" || arg == "-h" || arg == "--version" || arg == "-V"
}
