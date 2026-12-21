#!/bin/sh
# Runs every test of the project on this machine. No online CI is used.
# Needs: JDK 17+, the Android SDK (ANDROID_HOME), gradle, Rust (cargo) and python3.
# Usage: sh tools/test-all.sh [--no-android]
set -e
cd "$(dirname "$0")/.."

step() { printf '\n== %s ==\n' "$1"; }

step "1/3 Content packs (schema, texts, SHA-256)"
python3 levels/tools/validate.py

if [ "$1" != "--no-android" ]; then
    step "2/3 Android: engine tests, app tests and screenshots"
    gradle --no-daemon -q :engine:test :app:testDebugUnitTest :app:recordRoborazziDebug
fi

step "3/3 Windows and browser engine: engine tests and screenshot tests"
(cd windows && cargo test --release)

printf '\nAll tests passed.\n'
