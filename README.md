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

You can build on Linux, Windows and macOS. The steps are the same, only the installation differs.

### Prerequisites

| Tool | Version | What it is for |
| --- | --- | --- |
| Git | Any recent one | On Windows it brings Git Bash, which runs the scripts |
| JDK | 25 (LTS) preferred, 17 or newer works | Starts Gradle, ktlint and detekt. Gradle itself builds with JDK 25, and downloads it if you have another version. |
| Android SDK | platform-tools | Android Studio is optional. Gradle downloads platform 37 and the build tools by itself. |
| Android NDK | Exactly 30.0.16248370 (r30) | Compiles the native code |
| [Rust](https://rustup.rs) | Through rustup | The right version and the Android target install themselves from `rust-toolchain.toml` |
| C++17 compiler | GCC, Clang, or Visual Studio on Windows | Builds the image kernels for your computer |
| Python | Any Python 3 with pip | Downloads Halide, CMake and Ninja into `.kernel-tools/` |
| cargo-ndk | 4.1.2 or newer, below 5 | Builds the Rust code for Android |
| cargo-deny | 0.22.3 or newer | Only to check new crates |

Only the NDK needs one exact version. `ndkVersion` in the Gradle files names it, and the build looks for that version only. This way every computer and CI use the same compiler, and a new NDK comes in as a change that is tested. Rust is fixed in the same way, but rustup takes care of it.

The NDK, `.kernel-tools/` and the build folders take about 6 GB. The downloads of Gradle come on top.

### 1. Install the tools

**Linux** (Ubuntu 22.04 or newer)

```bash
sudo apt install git curl unzip build-essential python3 python3-pip openjdk-25-jdk
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**macOS**, with [Homebrew](https://brew.sh)

```bash
xcode-select --install
brew install --cask temurin@25
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Windows**, in PowerShell

```powershell
winget install Git.Git
winget install EclipseAdoptium.Temurin.25.JDK
winget install Python.Python.3.13
winget install Microsoft.VisualStudio.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install Rustlang.Rustup
```

Close PowerShell after that, and use Git Bash for all other commands in this file.

### 2. Install the Android SDK and NDK

Google's [Android CLI](https://developer.android.com/tools/agents/android-cli) installs both without Android Studio. Install the CLI first:

```bash
# Linux
curl -fsSL https://dl.google.com/android/cli/latest/linux_x86_64/install.sh | bash
# macOS with Apple silicon. For Intel, use darwin_x86_64.
curl -fsSL https://dl.google.com/android/cli/latest/darwin_arm64/install.sh | bash
```

```powershell
# Windows, in PowerShell
curl.exe -fsSL https://dl.google.com/android/cli/latest/windows_x86_64/install.cmd -o "$env:TEMP\i.cmd"; & "$env:TEMP\i.cmd"
```

Then open a new terminal and run this on every system. It accepts the license of the SDK for you, so read the [terms](https://developer.android.com/studio/terms) first.

```bash
android sdk install platform-tools ndk/30.0.16248370
android info sdk
```

The second command prints the folder of the SDK. To choose another folder, add `--sdk=<folder>` after `android`.

With Android Studio instead: open the SDK Manager, then the tab **SDK Tools**. Turn on **Show Package Details** and choose **NDK (Side by side)** 30.0.16248370 and **Android SDK Platform-Tools**.

Set `ANDROID_HOME` to the folder of the SDK, and add its folder `platform-tools` to your `PATH`. These are the usual folders:

| System | Folder |
| --- | --- |
| Linux | `~/Android/Sdk` |
| macOS | `~/Library/Android/sdk` |
| Windows | `%LOCALAPPDATA%\Android\Sdk` |

On Windows, the path of the SDK must have no spaces, or the camera probe does not build. If your user name has a space, choose another folder, such as `C:\Android\Sdk`.

### 3. Get the code and build

On Windows, clone into a short path without spaces, such as `C:\src`.

```bash
cargo install cargo-ndk --locked --version "^4.1.2"
git clone https://github.com/lordarcadius/Camphore.git
cd Camphore
./scripts/setup-kernel-tools.sh
./gradlew :app:assembleDebug
```

The APK is `app/build/outputs/apk/debug/app-debug.apk`. Run the setup script again when `kernels/requirements.txt` changes.

### 4. Run the checks

```bash
./scripts/check.sh
```

This runs format, lint and all tests that need no phone. [AGENTS.md](AGENTS.md#commands) lists the single commands.

### 5. Run it on a phone

You need a 64-bit ARM phone (arm64-v8a) with Android 15 or newer and USB debugging on. An x86 emulator cannot run the app.

```bash
./gradlew :app:installDebug
```

### What is tested

| System | Tested |
| --- | --- |
| Linux | By CI, for `master` and for pull requests |
| Windows | Once on a machine of GitHub, on 2026-12-26, with NDK r29. Not with Android Studio or a phone. |
| macOS | Once on a machine of GitHub with macOS 26 and Apple silicon, on 2026-12-26, with NDK r29. Not the Rust tests, and not with Android Studio or a phone. |

- **Windows:** `./scripts/check-16kb.sh` needs `unzip`. Git Bash on the machine of GitHub had none, so this check did not finish there. CI runs it.
- **macOS:** `./scripts/update-dependency-checksums.sh` needs GNU sed, which macOS does not have.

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
