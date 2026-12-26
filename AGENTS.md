# Camphore: instructions for coding agents

Open-source Android camera app with its own RAW computational photography pipeline. First device: OnePlus 13. Android 15 and later only.

These rules are for every coding agent. Codex and most other tools read this file directly. Claude Code reads it through `CLAUDE.md`. Edit the rules here only.

## Where things are

| File | Use it for |
| --- | --- |
| [PROGRESS.md](PROGRESS.md) | Current phase, next steps, status of every requirement, open decisions, log |
| [docs/PRD.md](docs/PRD.md) | The full spec. Requirement IDs (CAP-001, PIPE-007 and so on) are stable. |
| [docs/PRD-pending-suggestions.md](docs/PRD-pending-suggestions.md) | Ideas nobody has accepted. Out of scope. |
| [docs/adr/](docs/adr/README.md) | Why the stack is what it is, and how to record a new decision |

The PRD is about 2,000 lines. Do not read it whole for one task. List the sections with `grep -n '^##' docs/PRD.md`, then read the ones the task cites.

## Every session

**Start**

1. Run `git fetch` and `git status`. The maintainer works from several PCs, so say so if this copy is behind or has uncommitted work.
2. Read **Now** and **Next steps** in `PROGRESS.md`.
3. Take one slice of one to three requirement IDs. Read their PRD sections and write a short plan before coding.

**End**

1. Run the checks below.
2. Update `PROGRESS.md` in the same change as the work: row status, **Now**, **Next steps** and one **Log** line.
3. Report what is done, what could not be verified, and whether anything is not committed or pushed. Work that is not pushed does not reach the other PCs.

## Stack

- Kotlin and Compose (app, camera layer), Rust (`core/`), Halide and Vulkan compute (`kernels/`), LiteRT (`ml/`).
- Camera2 API only. No hidden APIs, no reflection into vendor code.
- The target folder layout is in PRD 6.2. `app/`, `camera/`, `core/`, `devices/`, `kernels/`, `schemas/` and `tools/` have content today. The other folders hold a README that names the requirement that fills them.

## Commands

These work today. CI runs the checks among them on `master` and on every pull request, except the ones that need a device:

```bash
./scripts/setup.sh --check                               # lists the tools this PC has and misses, installs nothing
./scripts/setup.sh --yes                                 # installs what is missing. Ask the person first.
./scripts/setup-kernel-tools.sh                          # part of setup.sh: Halide, CMake and Ninja, when kernels/requirements.txt changes
./scripts/build.sh [debug|release|probe|all] [--install] # builds the APKs and prints where they are
./scripts/check.sh                                       # format, lint, unit tests and schemas in one go, no device needed
./gradlew :app:assembleDebug                             # debug build, runs cargo-ndk, CMake and Halide too
./gradlew test                                           # Kotlin unit tests
./gradlew lintDebug                                      # Android lint
./scripts/lint-kotlin.sh [--fix]                         # ktlint and detekt, --fix corrects the format
./gradlew :app:connectedDebugAndroidTest                 # tests on an attached arm64 device
./gradlew :camera:connectedDebugAndroidTest              # camera tests on an attached device or emulator
./gradlew :tools:camera-probe:connectedDebugAndroidTest  # Vulkan import test on an attached device or emulator
./tools/camera-probe/run.sh [output folder]              # tests the cameras of an attached phone (CAL-001), about ten minutes
cargo test --workspace                                   # Rust tests on the desktop
UPDATE_SCHEMAS=1 cargo test --workspace                  # writes schemas/ after a change to the Rust types
cargo run -p camphore-cli -- verify-pack <folder>        # checks a device pack, --json for scripts
cargo run -p camphore-cli -- profile validate <file>     # checks a profile.json, --json for scripts
cargo run -p camphore-cli -- golden check                # compares renders with testdata/golden/, cargo test does it too
cargo clippy --workspace --all-targets -- -D warnings    # Rust lint
cargo fmt --check                                        # Rust format
cargo deny --locked --workspace check                    # licenses, advisories and sources of the crates
./scripts/update-dependency-checksums.sh                 # after a change to a Gradle library or plugin version: checksums and lockfile
./scripts/check-16kb.sh                                  # builds both APKs, checks 16 KB alignment (TEST-004)
./scripts/check-permissions.sh                           # builds the APKs, checks that none has the INTERNET permission (SEC-001)
./scripts/check-dco.sh origin/master HEAD                # checks the sign-off of commits that are not pushed yet
```

These are planned and do not exist yet. Move each one up when its task creates it.

| Command | Purpose |
| --- | --- |
| `cargo run -p camphore-cli -- render\|compare\|bench` | Desktop CLI |

## Hard rules

- Config, tunings, device packs, looks and models are data validated by JSON Schema. Never load or execute downloaded code.
- No `INTERNET` permission, analytics or crash-reporting SDK.
- No new dependency without a license check (Apache-2.0, MIT and BSD are fine, GPL is not) and an entry in `THIRD_PARTY_NOTICES`.
- Gradle checks every download against `gradle/verification-metadata.xml`. If a checksum is different and no version changed, stop and tell the maintainer. Do not update the file to get past it. If a file is missing in it, which can happen on macOS, Windows or in Android Studio, say which one.
- All native libraries must be 16 KB page aligned.
- Pipeline output must be deterministic. The CPU reference is the golden result. GPU output must match it within tolerance.
- Never lose a capture. Never block the UI or camera thread.
- Do not use third-party brand names for looks or profiles.
- Schema changes need a version bump, a migration, and an ADR or RFC note.
- Do not edit `testdata/` or golden outputs unless the task says so. Explain every golden update in the PR.

## Style

- Rust: clean under rustfmt and clippy. `unsafe` only with a justification and a safety note.
- Kotlin: clean under ktlint and detekt. `detekt-baseline.xml` lists older findings, do not add new ones to it. State flows down, events flow up.
- Comments only where the logic is not obvious, one line, about the code as it is now. No history in comments.
- Larger functions get a short bullet summary above them instead of comments inside.
- Commits: Conventional Commits, with requirement IDs and a DCO sign-off (`git commit -s`). No AI co-author or "generated with" lines in commits or PRs.

## Definition of done

Code, tests at the right layers, schemas and docs updated, a budget entry if speed or memory is affected, inspector support for new stages, a changelog line, and the acceptance criteria of the task pass. Then mark the row `done` in `PROGRESS.md`.

## When blocked

Stop if a decision is open in `PROGRESS.md`, or if a device behavior cannot be checked without a phone. Do not guess the result. Write down what is needed (a decision, a probe command, a capture), mark the row `blocked`, and continue with the parts that do not depend on it.

If the work conflicts with the PRD, ask the maintainer. Do not drop or change a requirement silently.
