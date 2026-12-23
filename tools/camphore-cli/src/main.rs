//! Desktop command line tool (PRD 18.4). Exit codes: 0 all good, 1 the input has problems, 2 the command could not run.

mod verify_pack;

use std::process::ExitCode;

const USAGE: &str = "Usage: camphore-cli verify-pack [--json] <folder>";
const COULD_NOT_RUN: u8 = 2;

fn main() -> ExitCode {
    let (options, words): (Vec<_>, Vec<_>) = std::env::args_os()
        .skip(1)
        .partition(|it| it.to_string_lossy().starts_with("--"));
    let as_json = options.iter().any(|it| it == "--json");
    let has_other_option = options.iter().any(|it| it != "--json");
    let result = match &words[..] {
        [command, folder] if command == "verify-pack" && !has_other_option => {
            verify_pack::run(folder.as_ref(), as_json)
        }
        _ => Err(USAGE.to_owned()),
    };
    result.unwrap_or_else(|message| {
        eprintln!("{message}");
        ExitCode::from(COULD_NOT_RUN)
    })
}
