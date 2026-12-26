# Sourced by other scripts from the root of the repo. Works in bash 3.2, the one of macOS.
# Sets os, sdk and ndk_version, and puts tools on the PATH that were installed after the terminal was opened.

case $(uname -s) in
    Linux) os=linux ;;
    Darwin) os=macos ;;
    MINGW* | MSYS*) os=windows ;;
    *) echo "$(uname -s) is not supported. Use Linux, macOS, or Git Bash on Windows." >&2; exit 1 ;;
esac

java_major() {
    "$1" -version 2>&1 | sed -nE 's/.*version "([0-9]+).*/\1/p' | head -n 1
}

# Usage: is_java_ok <program>   Gradle needs Java 17 or newer to start.
is_java_ok() {
    local major
    major=$(java_major "$1") || true
    [ "${major:-0}" -ge 17 ]
}

has_pip() {
    "$1" -m pip --version >/dev/null 2>&1
}

# Usage: prefer <test> <program>...
# If none passes the test, looks for one further back in the PATH. Windows has a python that only opens the store.
prefer() {
    local test=$1 program
    shift
    for program in "$@"; do
        if "$test" "$program"; then return; fi
    done
    while read -r program; do
        if "$test" "$program"; then
            PATH=$(dirname "$program"):$PATH
            return
        fi
    done < <(type -ap "$@")
}

find_tools() {
    PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
    # Homebrew has rustup on the PATH, but not cargo.
    if [ $os = macos ]; then PATH=$PATH:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin; fi
    if [ $os = windows ]; then
        local installed
        installed=$(powershell.exe -NoProfile -Command \
            "[Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')")
        PATH=$PATH:$(cygpath -u -p "$(tr -d '\r' <<<"$installed")")
    fi

    # gradlew takes Java from JAVA_HOME first, the lint script takes it from the PATH.
    if [ -n "${JAVA_HOME:-}" ]; then
        if is_java_ok "$JAVA_HOME/bin/java"; then
            if [ $os = windows ]; then
                PATH=$(cygpath -u "$JAVA_HOME")/bin:$PATH
            else
                PATH=$JAVA_HOME/bin:$PATH
            fi
        else
            echo "JAVA_HOME has no Java 17 or newer, so this script ignores it: $JAVA_HOME" >&2
            unset JAVA_HOME
        fi
    fi
    prefer is_java_ok java
    prefer has_pip python3 python
}

# In the order of Gradle: local.properties, then ANDROID_HOME. After that the usual folder of the system.
sdk_folder() {
    local folder=
    if [ -f local.properties ]; then
        folder=$(sed -n 's/^sdk\.dir=//p' local.properties | tr -d '\r' | sed 's/\\\(.\)/\1/g')
    fi
    folder=${folder:-${ANDROID_HOME:-}}
    if [ -z "$folder" ]; then
        case $os in
            linux) folder=$HOME/Android/Sdk ;;
            macos) folder=$HOME/Library/Android/sdk ;;
            windows)
                folder=$LOCALAPPDATA/Android/Sdk
                # The NDK does not work in a path with spaces.
                case $folder in *" "*) folder=C:/Android/Sdk ;; esac
                ;;
        esac
    fi
    if [ $os = windows ]; then
        cygpath -m "$folder"
    else
        echo "$folder"
    fi
}

find_tools
sdk=$(sdk_folder)
ndk_version=$(sed -n 's/^ *ndkVersion = "\(.*\)"$/\1/p' app/build.gradle.kts)
