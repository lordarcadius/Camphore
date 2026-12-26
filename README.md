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

The same two scripts work on Linux, macOS and Windows.

### 1. Get the code

You need [Git](https://git-scm.com). On Windows, install it with `winget install Git.Git`, then **open Git Bash** and use it for every command in this file. In PowerShell, `bash` can start WSL instead. Clone into a short path without spaces, such as `C:\src`.

```bash
git clone https://github.com/lordarcadius/Camphore.git
cd Camphore
```

### 2. Set up your computer

```bash
./scripts/setup.sh
```

It lists what is missing, asks once, and installs only that. It uses `apt` on Linux, [Homebrew](https://brew.sh) on macOS and `winget` on Windows. Run it again at any time, for example after a `git pull`.

| Option | What it does |
| --- | --- |
| `--check` | Only lists what is there and what is missing |
| `--yes` | Does not ask, and accepts [Google's terms](https://developer.android.com/studio/terms) for the Android SDK |

### 3. Build

```bash
./scripts/build.sh
```

| Command | Result |
| --- | --- |
| `./scripts/build.sh` | The app for development |
| `./scripts/build.sh release` | The optimized app. It is not signed, so a phone does not accept it. |
| `./scripts/build.sh probe` | The [camera probe](tools/camera-probe/README.md) |
| `./scripts/build.sh all` | These three |
| `./scripts/build.sh --install` | Builds the app and installs it on the attached phone. Works with `probe` too. |

The script prints where the APKs are. For `--install` you need a 64-bit ARM phone (arm64-v8a) with Android 15 or newer and USB debugging on. An x86 emulator cannot run the app.

### 4. Check your change

```bash
./scripts/check.sh
```

This runs format, lint and all tests that need no phone. [AGENTS.md](AGENTS.md#commands) lists the single commands.

### What the setup installs

Use this list if you want to install the tools yourself, or if your Linux has no `apt`.

| Tool | Version | What it is for |
| --- | --- | --- |
| JDK | 25 (LTS) preferred, 17 or newer works | Starts Gradle, ktlint and detekt. Gradle itself builds with JDK 25, and downloads it if you have another version. |
| C++17 compiler | GCC, Clang, or Visual Studio Build Tools with "Desktop development with C++" on Windows | Builds the image kernels for your computer |
| Python | Any Python 3 with pip | Downloads Halide, CMake and Ninja into `.kernel-tools/` |
| [Rust](https://rustup.rs) | Through rustup | `rust-toolchain.toml` names the version and the Android target |
| cargo-ndk | 4.1.2 or newer, below 5 | Builds the Rust code for Android |
| Android SDK | platform-tools | Gradle downloads platform 37 and the build tools by itself |
| Android NDK | Exactly 30.0.16248370 (r30) | Compiles the native code |
| cargo-deny | 0.22.3 or newer | Only to check new crates. The setup does not install it. |

- **NDK:** `ndkVersion` in the Gradle files names one version, and the build looks for that version only. This way every computer and CI use the same compiler, and a new NDK comes in as a change that is tested.
- **Android SDK and NDK:** the setup uses Google's [Android CLI](https://developer.android.com/tools/agents/android-cli). The SDK Manager in Android Studio works too: in the tab **SDK Tools**, turn on **Show Package Details**.
- **Folder of the SDK:** the setup takes it from `local.properties`, then from `ANDROID_HOME`, then the usual folder of your system. On Windows its path must have no spaces, or the camera probe does not build.
- **Disk space:** the NDK, Rust, `.kernel-tools/` and the build folders take about 8 GB. The downloads of Gradle, and the Visual Studio Build Tools on Windows, come on top.

### What is tested

CI builds and checks every change on Linux. On 2026-12-26, `setup.sh --yes`, `build.sh all` and `check.sh` also passed on machines of GitHub, where the tools that the setup installs were missing or hidden:

| System | Variants |
| --- | --- |
| Linux | Ubuntu 22.04, Ubuntu 24.04, Debian 13 |
| macOS 26, Apple silicon | With rustup from Homebrew, and without rustup |
| Windows, in Git Bash | With Visual Studio, and without it. Then the setup installs the C++ compiler too. |

Not tested:

- `build.sh --install`, and the app on a phone.
- Android Studio, on any system.
- On macOS: the installation of Apple's command line tools and of Python, and a Mac with an Intel processor.
- Linux without `apt`. The setup prints the packages that you need to install.

Two scripts for maintainers need more tools: `check-16kb.sh` needs `unzip`, which Git Bash can miss, and `update-dependency-checksums.sh` needs GNU sed, which macOS does not have.

## Continue on another PC

1. Clone the repo, or run `git pull` if you already have it. Then run `./scripts/setup.sh`, it installs what this PC misses.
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
