# Movo build and install tasks.
#
# `build` needs cargo; `install` only copies what is already in target/release,
# so the two can run as different users sharing this directory.
#
#   just build
#   sudo just install                      (prefix /usr/local)
#   just prefix=$HOME/.local build install

set shell := ["bash", "-euo", "pipefail", "-c"]

app_id := "io.github.sachesi.Movo"
crate := "movo"
version := `sed -n 's/^version = "\(.*\)"/\1/p' crates/movo-desktop/Cargo.toml | head -n1`
prefix := env("PREFIX", "/usr/local")
destdir := env("DESTDIR", "")
bindir := destdir + prefix + "/bin"
datadir := destdir + prefix + "/share"
data := "crates/movo-desktop/data"
release := "target/release"

default:
    @just --list

# Release build of the desktop application.
build:
    cargo build --release --locked -p {{crate}}

# Debug build of the desktop application.
build-debug:
    cargo build --locked -p {{crate}}

# Run the desktop application uninstalled.
run *args:
    cargo run --locked -p {{crate}} -- {{args}}

# Formatting, clippy, desktop entry and metainfo validation.
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    desktop-file-validate "{{data}}/{{app_id}}.desktop"
    appstreamcli validate --no-net "{{data}}/{{app_id}}.metainfo.xml"

# Unit and integration tests across the workspace.
test:
    cargo test --workspace --locked

# Dependency advisory check.
deny:
    cargo deny check advisories

# Install the desktop release build. Does not build: run `just build` first.
install:
    @test -x "{{release}}/{{crate}}" || { echo "error: {{release}}/{{crate}} missing; run 'just build' first" >&2; exit 1; }
    install -Dm755 "{{release}}/{{crate}}" "{{bindir}}/{{crate}}"
    install -Dm644 "{{data}}/{{app_id}}.desktop" "{{datadir}}/applications/{{app_id}}.desktop"
    install -Dm644 "{{data}}/{{app_id}}.metainfo.xml" "{{datadir}}/metainfo/{{app_id}}.metainfo.xml"
    install -Dm644 "{{data}}/icons/hicolor/scalable/apps/{{app_id}}.svg" "{{datadir}}/icons/hicolor/scalable/apps/{{app_id}}.svg"
    install -Dm644 "{{data}}/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg" "{{datadir}}/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg"
    install -Dm644 "{{data}}/icons/hicolor/512x512/apps/{{app_id}}.png" "{{datadir}}/icons/hicolor/512x512/apps/{{app_id}}.png"
    # A staged install (DESTDIR) leaves the caches to the package manager's triggers.
    [ -n "{{destdir}}" ] || gtk4-update-icon-cache -qtf "{{datadir}}/icons/hicolor" 2>/dev/null || gtk-update-icon-cache -qtf "{{datadir}}/icons/hicolor" 2>/dev/null || true
    [ -n "{{destdir}}" ] || update-desktop-database -q "{{datadir}}/applications" 2>/dev/null || true
    @echo "installed to {{prefix}}"

# Remove what install put in place, with the same prefix.
uninstall:
    rm -f "{{bindir}}/{{crate}}"
    rm -f "{{datadir}}/applications/{{app_id}}.desktop" "{{datadir}}/metainfo/{{app_id}}.metainfo.xml"
    rm -f "{{datadir}}/icons/hicolor/scalable/apps/{{app_id}}.svg" "{{datadir}}/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg" "{{datadir}}/icons/hicolor/512x512/apps/{{app_id}}.png"
    [ -n "{{destdir}}" ] || gtk4-update-icon-cache -qtf "{{datadir}}/icons/hicolor" 2>/dev/null || gtk-update-icon-cache -qtf "{{datadir}}/icons/hicolor" 2>/dev/null || true
    [ -n "{{destdir}}" ] || update-desktop-database -q "{{datadir}}/applications" 2>/dev/null || true

# Regenerate desktop and Android raster icons from their SVG masters.
icons:
    #!/usr/bin/env bash
    set -euo pipefail
    command -v rsvg-convert >/dev/null || { echo "Install librsvg (rsvg-convert)" >&2; exit 1; }
    mkdir -p "{{data}}/icons/hicolor/512x512/apps"
    rsvg-convert -w 512 -h 512 "{{data}}/icons/hicolor/scalable/apps/{{app_id}}.svg" \
        -o "{{data}}/icons/hicolor/512x512/apps/{{app_id}}.png"
    src=design/icons
    res=android/app/src/main/res
    # The masters are built from drop-shadow filters, which VectorDrawable cannot express, so the
    # adaptive icon layers ship as bitmaps. Only the monochrome layer stays a vector.
    for bucket in mdpi:108 hdpi:162 xhdpi:216 xxhdpi:324 xxxhdpi:432; do
        density="${bucket%%:*}"; size="${bucket##*:}"
        mkdir -p "$res/drawable-$density"
        for layer in ic_launcher_background ic_launcher_foreground; do
            rsvg-convert -w "$size" -h "$size" "$src/$layer.svg" -o "$res/drawable-$density/$layer.png"
        done
    done
    # Launcher icon, 48dp. Used on Android 6 to 7.1, which predate adaptive icons.
    for bucket in mdpi:48 hdpi:72 xhdpi:96 xxhdpi:144 xxxhdpi:192; do
        density="${bucket%%:*}"; size="${bucket##*:}"
        mkdir -p "$res/mipmap-$density"
        rsvg-convert -w "$size" -h "$size" "$src/icon_phone.svg" -o "$res/mipmap-$density/ic_launcher.png"
    done
    # Leanback banner: 320x180, at the density every television reports.
    mkdir -p "$res/drawable-xhdpi"
    rsvg-convert -w 320 -h 180 "$src/banner_tv_minimal_320x180.svg" -o "$res/drawable-xhdpi/tv_banner.png"
    echo "Regenerated icons under {{data}}/icons and $res"

# Serve the local stand-in provider for testing.
fake-provider address="127.0.0.1:18765":
    cargo run --locked -p movo-fake-provider -- {{address}}

# Drive the desktop app against the stand-in provider in a private Wayland session.
test-desktop-headless scenario="":
    cargo build --locked -p {{crate}} -p movo-fake-provider --features {{crate}}/test-provider
    tests/headless/desktop.sh "{{scenario}}"

_gradle *args:
    #!/usr/bin/env bash
    set -euo pipefail
    sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
    test -d "$sdk" || { echo "Android SDK not found: $sdk" >&2; exit 1; }
    ndk="${ANDROID_NDK_HOME:-$sdk/ndk/29.0.14206865}"
    test -d "$ndk" || { echo "Android NDK 29.0.14206865 not found: $ndk" >&2; exit 1; }
    command -v cargo-ndk >/dev/null || { echo "Install cargo-ndk: cargo install cargo-ndk --locked" >&2; exit 1; }
    cd android
    ANDROID_HOME="$sdk" ANDROID_NDK_HOME="$ndk" ./gradlew {{args}}

# Build the debug Android APK.
apk:
    @just _gradle assembleDebug
    @echo "APK: android/app/build/outputs/apk/debug/app-debug.apk"

# Build, align, sign, and verify the release Android APK.
apk-release:
    #!/usr/bin/env bash
    set -euo pipefail
    : "${MOVO_KEYSTORE:?Set MOVO_KEYSTORE to the release keystore path}"
    : "${MOVO_KEY_ALIAS:?Set MOVO_KEY_ALIAS to the release key alias}"
    : "${MOVO_KEYSTORE_PASSWORD:?Set MOVO_KEYSTORE_PASSWORD}"
    export MOVO_KEY_PASSWORD="${MOVO_KEY_PASSWORD:-$MOVO_KEYSTORE_PASSWORD}"
    test -f "$MOVO_KEYSTORE" || { echo "Release keystore not found: $MOVO_KEYSTORE" >&2; exit 1; }
    sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
    test -d "$sdk" || { echo "Android SDK not found: $sdk" >&2; exit 1; }
    ndk="${ANDROID_NDK_HOME:-$sdk/ndk/29.0.14206865}"
    test -d "$ndk" || { echo "Android NDK 29.0.14206865 not found: $ndk" >&2; exit 1; }
    build_tools="$sdk/build-tools/36.0.0"
    test -x "$build_tools/zipalign" || { echo "zipalign not found: $build_tools" >&2; exit 1; }
    test -x "$build_tools/apksigner" || { echo "apksigner not found: $build_tools" >&2; exit 1; }
    command -v cargo-ndk >/dev/null || { echo "Install cargo-ndk: cargo install cargo-ndk --locked" >&2; exit 1; }
    # The build file falls back to versionCode 4 when nothing is passed in, which would ship
    # every release built here as the same version forever. Derive both from git instead of
    # relying on that fallback: the commit count is monotonic, so it always outgrows the last
    # release even if a tag is missing a bump.
    version_name="$(git describe --tags --abbrev=0 2>/dev/null)" || { echo "No git tag reachable for the release version; tag the commit first (e.g. git tag v0.4.0)" >&2; exit 1; }
    version_name="${version_name#v}"
    version_code="$(git rev-list --count HEAD 2>/dev/null)" || { echo "Unable to read the git commit count for the release version code" >&2; exit 1; }
    cd android
    ANDROID_HOME="$sdk" ANDROID_NDK_HOME="$ndk" ./gradlew assembleRelease -Pmovo.versionCode="$version_code" -Pmovo.versionName="$version_name"
    unsigned="$PWD/app/build/outputs/apk/release/app-release-unsigned.apk"
    output="$PWD/app/build/outputs/apk/release/movo-release.apk"
    test -f "$unsigned" || { echo "Unsigned release APK not found: $unsigned" >&2; exit 1; }
    "$build_tools/zipalign" -f -P 16 4 "$unsigned" "$output"
    "$build_tools/apksigner" sign \
        --ks "$MOVO_KEYSTORE" \
        --ks-key-alias "$MOVO_KEY_ALIAS" \
        --ks-pass env:MOVO_KEYSTORE_PASSWORD \
        --key-pass env:MOVO_KEY_PASSWORD \
        --v4-signing-enabled false \
        "$output"
    "$build_tools/zipalign" -c -P 16 4 "$output"
    "$build_tools/apksigner" verify --verbose --print-certs "$output"
    # Kept alongside the APK it belongs to: retrace needs the exact mapping for a release build to
    # turn an obfuscated stack trace back into real names, and R8 overwrites this file on every run.
    mapping="app/build/outputs/mapping/release/mapping.txt"
    test -f "$mapping" || { echo "R8 mapping file not found: $PWD/$mapping" >&2; exit 1; }
    mapping_output="$(dirname "$output")/movo-release-$version_name-mapping.txt"
    cp "$mapping" "$mapping_output"
    # Under the name the release asset carries, so `sha256sum -c` matches a downloaded copy.
    checksum_output="$(dirname "$output")/movo-$version_name.apk.sha256"
    (cd "$(dirname "$output")" && cp -f movo-release.apk "movo-$version_name.apk" && sha256sum "movo-$version_name.apk" > "$checksum_output")
    echo "APK: $(dirname "$output")/movo-$version_name.apk"
    echo "Checksum: $checksum_output"
    echo "Mapping: $mapping_output"

# Run Android unit tests and lint, then build the debug APK.
apk-check:
    @just _gradle testDebugUnitTest lintDebug assembleDebug assembleDebugAndroidTest
    @echo "APK: android/app/build/outputs/apk/debug/app-debug.apk"

# Build and install the debug APK on a connected device.
apk-install: apk
    #!/usr/bin/env bash
    set -euo pipefail
    sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
    "$sdk/platform-tools/adb" install -r android/app/build/outputs/apk/debug/app-debug.apk

# Run Android instrumentation tests on a connected device or emulator.
apk-test-device:
    @just _gradle connectedDebugAndroidTest
    @echo "Report: android/app/build/reports/androidTests/connected/"

# Run the Android app against the real core and stand-in provider on this machine.
test-android-headless:
    tests/headless/android.sh

# Run Android instrumented tests against the stand-in provider on a device or emulator.
test-android-device:
    tests/headless/device.sh
