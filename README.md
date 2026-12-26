# Camphore

An open-source Android camera app that replaces the phone maker's image processing with its own pipeline. It captures bursts of RAW frames, aligns and merges them, and renders photos with natural detail and natural color.

**Natural by default, controllable by design.**

> **Status: Phase 0, foundations and feasibility.** There is no working camera yet. The app is still the starter template. See [PROGRESS.md](PROGRESS.md) for what is done and what comes next.

## Why

Stock camera apps often overdo it: oil-painting textures, synthetic-looking text when zoomed, oversharpened edges, and color that changes between lenses. Users cannot change any of it. Camphore aims to fix that with a pipeline you can see, tune and share.

## What v1.0 will do

- Merge RAW bursts for low noise and high dynamic range, with no invented detail.
- Keep exposure and color matched across lenses while zooming.
- Offer night, portrait, selfie, video and Pro modes, with RAW (DNG) output.
- Let you inspect every pipeline stage, change it, and share the result as a profile file.
- Add new phones through data files (device packs), with no code change.
- Work fully offline. No network permission, no accounts, no telemetry.

The first supported phone is the OnePlus 13. Android 15 (API 35) is the minimum.

## Roadmap

| Phase | Goal | Ships |
| --- | --- | --- |
| **0 (now)** | Foundations and feasibility | Nothing public |
| 1 | Working camera end to end on the main lens | Internal alpha |
| 2 | Core image quality, Pro mode, tuning | Public beta |
| 3 | Multi-lens and zoom | Beta update |
| 4 | Portrait and selfie | Beta update |
| 5 | Video | Beta update |
| 6 | Community, polish and release | v1.0 |

## Tech stack

| Part | Technology | In the repo |
| --- | --- | --- |
| App and UI | Kotlin, Jetpack Compose | Starter template |
| Camera layer | Kotlin, Camera2 | Capability report only |
| Core and pipeline | Rust | Bridge to the app only |
| Image kernels | Halide, Vulkan compute | One small test kernel |
| ML | LiteRT | Not yet |

The architecture and the planned folder layout are in [section 6 of the PRD](docs/PRD.md#6-architecture-and-tech-stack).

## Build

You need:

- A recent Android Studio, or the Android SDK with platform 37
- JDK 17 or newer to start Gradle. Gradle downloads the JDK it runs on by itself.
- Android NDK 29.0.14206865: `sdkmanager "ndk;29.0.14206865"`, or the SDK Manager in Android Studio
- [Rust](https://rustup.rs). The right version and the Android target install themselves from `rust-toolchain.toml`.
- cargo-ndk: `cargo install cargo-ndk --locked --version 4.1.2`
- cargo-deny, only to check new crates: `cargo install cargo-deny --locked --version 0.22.3`
- A C++17 compiler for your computer, such as GCC or Clang. `cargo` and the compiler must be on your `PATH`.
- Python 3 with pip. The setup script below uses it to download Halide, CMake and Ninja into `.kernel-tools/` (about 260 MB). Run the script again when `kernels/requirements.txt` changes.

```bash
git clone https://github.com/lordarcadius/Camphore.git
cd Camphore
./scripts/setup-kernel-tools.sh
./gradlew :app:assembleDebug
./gradlew test
cargo test --workspace
```

The app runs on 64-bit ARM phones only (arm64-v8a). An x86 emulator cannot run it.

CI builds on Linux only. Android Studio writes the SDK path to `local.properties`. Without Android Studio, set `ANDROID_HOME`.

### Windows

The app, the camera probe and all tests that need no device were tried once on a Windows machine of GitHub, on 2026-12-26. A phone on USB and Android Studio were not tried on Windows.

- The C++ compiler has to be the one of Visual Studio: install the Build Tools with "Desktop development with C++". Rust needs them too.
- Clone into a short path without spaces, such as `C:\src\Camphore`.
- The Android SDK needs a path without spaces too, or the camera probe does not build. Android Studio puts it into your user folder, so choose another one if your user name has a space.
- Run the scripts in Git Bash. In PowerShell, use `gradlew.bat`.
- `./scripts/check-16kb.sh` needs `unzip`. Git Bash on the machine of GitHub had none, so this check did not finish there. CI runs it for `master` and for pull requests.

## Continue on another PC

1. Clone the repo, or run `git pull` if you already have it.
2. Open [PROGRESS.md](PROGRESS.md) and read **Now** and **Next steps**.
3. Start your coding agent in the repo folder. Codex reads [AGENTS.md](AGENTS.md) and Claude Code reads [CLAUDE.md](CLAUDE.md), which loads the same rules. "Read PROGRESS.md and continue with the next step" is enough to begin.
4. Before you leave a PC, commit and push. The tracker only helps if it is pushed.

## Documents

| File | What it is |
| --- | --- |
| [PROGRESS.md](PROGRESS.md) | Tracker: status, next steps, decisions, log |
| [docs/PRD.md](docs/PRD.md) | Full product and technical spec |
| [docs/PRD-pending-suggestions.md](docs/PRD-pending-suggestions.md) | Proposals not yet accepted |
| [docs/adr/](docs/adr/README.md) | Architecture decisions and the reasons for them |
| [AGENTS.md](AGENTS.md) | Rules for coding agents |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report bugs and send changes |
| [GOVERNANCE.md](GOVERNANCE.md) | Who decides what, and how changes are reviewed |
| [SECURITY.md](SECURITY.md) | How to report a vulnerability in private |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | How we treat each other |

## License

The source code is under the [Apache License 2.0](LICENSE). Other software it uses is listed in [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).
