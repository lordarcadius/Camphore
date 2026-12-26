#!/usr/bin/env bash
# Installs what this computer needs to build Camphore. Works on Linux, on macOS, and on Windows in Git Bash.
# Usage: setup.sh [--check | --yes]
# - no option: lists what is missing, asks once, and installs only that
# - --check: only lists, and fails if something is missing
# - --yes: installs without a question, and accepts Google's terms for the Android SDK
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/tools-env.sh

mode=${1:-ask}
case $mode in
    ask | --check | --yes) ;;
    *) sed -n '2,6s/^# //p' "$0"; exit 2 ;;
esac

rust_version=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
missing=

# In the repo, even `rustup --version` installs Rust. Versions before 1.28 do not know this variable.
export RUSTUP_AUTO_INSTALL=0

# Usage: report <key> <name> <what was found, or nothing>
report() {
    if [ -n "$3" ]; then
        printf '  ok       %-22s %s\n' "$2" "$3"
    else
        printf '  MISSING  %s\n' "$2"
        missing="$missing $1"
    fi
}

is_missing() {
    case "$missing " in *" $1 "*) ;; *) return 1 ;; esac
}

compiler_found() {
    case $os in
        linux) c++ --version ;;
        # Without its tools, macOS opens a window for every call of the compiler.
        macos) xcode-select -p >/dev/null && c++ --version ;;
        windows)
            "$(cygpath -u 'C:\Program Files (x86)')/Microsoft Visual Studio/Installer/vswhere.exe" -products '*' -latest \
                -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName
            ;;
    esac 2>/dev/null | head -n 1
}

java_found() {
    if is_java_ok java; then java -version 2>&1 | sed -n 's/.*version "\([^"]*\)".*/\1/p' | head -n 1; fi
}

python_found() {
    local python
    for python in python3 python; do
        if has_pip "$python"; then
            "$python" --version
            return
        fi
    done
}

# Asks for the list first, because rustup installs a missing version when it is asked for its targets.
rust_found() {
    case $(rustup toolchain list 2>/dev/null) in *"$rust_version-"*) ;; *) return 0 ;; esac
    case $(rustup target list --installed --toolchain "$rust_version" 2>/dev/null) in
        *aarch64-linux-android*) echo "$rust_version" ;;
    esac
}

cargo_ndk_found() {
    if [ -n "$(rust_found)" ]; then cargo ndk --version 2>/dev/null | grep -E ' 4\.(1\.[2-9]|1\.[1-9][0-9]|[2-9]|[1-9][0-9])' || true; fi
}

# Usage: sdk_package_found <folder in the SDK>
sdk_package_found() {
    if [ -f "$sdk/$1/source.properties" ]; then sed -n 's/^Pkg\.Revision *= *//p' "$sdk/$1/source.properties" | tr -d '\r'; fi
}

kernel_tools_found() {
    if cmp -s kernels/requirements.txt .kernel-tools/requirements.txt; then echo ".kernel-tools/"; fi
}

check() {
    missing=
    echo "Tools for Camphore on $os:"
    if [ $os = linux ]; then report base "curl and unzip" "$(command -v curl >/dev/null && command -v unzip >/dev/null && echo found)"; fi
    report compiler "C++ compiler" "$(compiler_found || true)"
    report java "JDK 17 or newer" "$(java_found)"
    report python "Python 3 with pip" "$(python_found)"
    report rustup "rustup" "$(cd / && rustup --version 2>/dev/null || true)"
    report rust "Rust $rust_version for Android" "$(rust_found)"
    report cargo-ndk "cargo-ndk 4" "$(cargo_ndk_found)"
    report platform-tools "SDK platform-tools" "$(sdk_package_found platform-tools)"
    report ndk "NDK $ndk_version" "$(sdk_package_found "ndk/$ndk_version")"
    report kernels "Halide, CMake, Ninja" "$(kernel_tools_found)"
    echo "  The Android SDK is in $sdk"
    case "$os $sdk" in
        "windows "*" "*) echo "  WARNING: the camera probe does not build if the path of the SDK has a space." ;;
    esac
}

# winget also fails if the program is already there. The check after the installation tells what is missing.
winget_install() {
    winget.exe install --exact --accept-package-agreements --accept-source-agreements --id "$@" || true
}

install_with_apt() {
    local packages=
    if is_missing base; then packages="curl unzip"; fi
    if is_missing compiler; then packages="$packages build-essential"; fi
    if is_missing java; then packages="$packages openjdk-25-jdk"; fi
    if is_missing python; then packages="$packages python3 python3-pip"; fi
    if [ -z "$packages" ]; then return; fi

    if ! command -v apt-get >/dev/null; then
        echo "This script can install packages on Ubuntu and Debian only. Install these, then run it again: $packages" >&2
        exit 1
    fi
    local sudo=sudo
    if [ "$(id -u)" = 0 ]; then sudo=; fi
    $sudo apt-get update
    # shellcheck disable=SC2086
    $sudo env DEBIAN_FRONTEND=noninteractive apt-get install --yes $packages
}

install_with_brew() {
    if is_missing compiler; then
        xcode-select --install || true
        echo "Finish the installation of Apple's command line tools in the window that opened, then run this script again." >&2
        exit 1
    fi
    if ! is_missing java && ! is_missing python; then return; fi
    if ! command -v brew >/dev/null; then
        echo "Install Homebrew from https://brew.sh, then run this script again." >&2
        exit 1
    fi
    if is_missing java; then brew install --cask temurin@25; fi
    if is_missing python; then brew install python; fi
}

install_with_winget() {
    if ! is_missing compiler && ! is_missing java && ! is_missing python && ! is_missing rustup; then return; fi
    if ! command -v winget.exe >/dev/null; then
        echo "Install 'App Installer' from the Microsoft Store, it brings winget. Then run this script again." >&2
        exit 1
    fi
    if is_missing compiler; then
        winget_install Microsoft.VisualStudio.BuildTools \
            --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
    fi
    if is_missing java; then winget_install EclipseAdoptium.Temurin.25.JDK; fi
    if is_missing python; then winget_install Python.Python.3.13; fi
    if is_missing rustup; then winget_install Rustlang.Rustup; fi
}

install_android_packages() {
    local packages=
    if is_missing platform-tools; then packages=platform-tools; fi
    if is_missing ndk; then packages="$packages ndk/$ndk_version"; fi
    if [ -z "$packages" ]; then return; fi

    if ! command -v android >/dev/null; then
        case $os in
            windows) winget_install Google.AndroidCLI ;;
            # The same installer for Linux and macOS, it finds out which one it is.
            *) curl -fsSL https://dl.google.com/android/cli/latest/linux_x86_64/install.sh | bash ;;
        esac
        find_tools
    fi
    mkdir -p "$sdk"
    # shellcheck disable=SC2086
    android --no-metrics --sdk="$sdk" sdk install $packages
}

# Gradle does not look in the usual folder by itself.
tell_gradle_the_sdk() {
    if [ -z "${ANDROID_HOME:-}" ] && ! grep -qs '^sdk\.dir=' local.properties; then
        # Android lint fails if the colon of a Windows path is not escaped.
        echo "sdk.dir=$sdk" | sed 's/:/\\:/' >>local.properties
        echo "Wrote the folder of the SDK to local.properties"
    fi
}

check
if [ -z "$missing" ]; then
    if [ "$mode" != --check ]; then tell_gradle_the_sdk; fi
    echo "Everything is there. Build with ./scripts/build.sh"
    exit
fi
if [ "$mode" = --check ]; then
    echo "Install what is missing with ./scripts/setup.sh"
    exit 1
fi

if [ "$mode" = ask ]; then
    if [ ! -t 0 ]; then
        echo "There is no terminal to ask in. Run this again with --yes to install what is missing." >&2
        exit 1
    fi
    echo
    echo "The Android SDK and NDK come under Google's terms: https://developer.android.com/studio/terms"
    read -r -p "Accept them and install what is missing? [y/N] " answer
    case $answer in [yY]*) ;; *) exit 1 ;; esac
fi

case $os in
    linux) install_with_apt ;;
    macos) install_with_brew ;;
    windows) install_with_winget ;;
esac
if is_missing rustup && [ $os != windows ]; then
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none
fi
find_tools
check >/dev/null
for tool in base compiler java python rustup; do
    if is_missing $tool; then
        check
        echo "Open a new terminal and run ./scripts/setup.sh again." >&2
        if [ "$os $tool" = "windows compiler" ]; then
            echo "If the compiler stays missing, add 'Desktop development with C++' in the Visual Studio Installer." >&2
        fi
        exit 1
    fi
done
if is_missing rust; then
    # Before 1.28, rustup needs a version to install, but installs the one of the repo when it shows it.
    rustup toolchain install --no-self-update || rustup show active-toolchain
fi
if is_missing cargo-ndk; then cargo install cargo-ndk --locked --version "^4.1.2"; fi
install_android_packages
if is_missing kernels; then ./scripts/setup-kernel-tools.sh; fi
tell_gradle_the_sdk

echo
check
if [ -n "$missing" ]; then
    echo "Something is still missing. Open a new terminal and run ./scripts/setup.sh again." >&2
    exit 1
fi
echo "Ready. Open a new terminal, then build with ./scripts/build.sh"
echo "For adb, add this folder to your PATH: $sdk/platform-tools"
