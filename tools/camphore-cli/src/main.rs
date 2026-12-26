//! Desktop command line tool (PRD 18.4). Exit codes: 0 all good, 1 the input has problems, 2 the command could not run.

mod golden;
mod metrics;
mod profile;
mod report;
mod verify_pack;

use std::process::ExitCode;

const USAGE: &str = "Usage:
  camphore-cli verify-pack [--json] <folder>
  camphore-cli profile validate [--json] <profile.json>
  camphore-cli golden check [--json] [folder]
  camphore-cli golden update [folder]
The folder of golden is testdata/golden if none is given.";
const COULD_NOT_RUN: u8 = 2;

fn main() -> ExitCode {
    let (options, words): (Vec<_>, Vec<_>) = std::env::args_os()
        .skip(1)
        .partition(|it| it.to_string_lossy().starts_with("--"));
    let as_json = options.iter().any(|it| it == "--json");
    let has_other_option = options.iter().any(|it| it != "--json");
    let result = match &words[..] {
        _ if has_other_option => Err(USAGE.to_owned()),
        [command, folder] if command == "verify-pack" => {
            verify_pack::run(folder.as_ref()).map(|it| it.print(as_json))
        }
        [command, action, file] if command == "profile" && action == "validate" => {
            profile::validate(file.as_ref()).map(|it| it.print(as_json))
        }
        [command, action, folder @ ..] if command == "golden" && folder.len() <= 1 => {
            let folder = folder
                .first()
                .map_or(golden::FOLDER.as_ref(), |it| it.as_ref());
            match action.to_str() {
                Some("check") => golden::check(folder).map(|it| it.print(as_json)),
                Some("update") if !as_json => golden::update(folder),
                _ => Err(USAGE.to_owned()),
            }
        }
        _ => Err(USAGE.to_owned()),
    };
    result.unwrap_or_else(|message| {
        eprintln!("{message}");
        ExitCode::from(COULD_NOT_RUN)
    })
}
