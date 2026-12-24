# tools

Camera probe, calibration tools, desktop CLI and bench.

| Folder | What it is |
| --- | --- |
| [camphore-cli](camphore-cli/src/main.rs) | Desktop command line tool. `cargo run -p camphore-cli -- verify-pack <folder>` checks a device pack (DEV-002), `profile validate <file>` checks a `profile.json` (CAL-003) |
| [camera-probe](camera-probe/README.md) | App that tests what a phone's cameras can do and saves the answers as JSON (CAL-001) |

Layout: [PRD 6.2](../docs/PRD.md#62-repository-layout).
