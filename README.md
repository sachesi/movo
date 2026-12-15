# Movo

Movo is an unofficial client for the HDRezka streaming site, written in Rust. One
provider engine (`movo-core`) is shared by two front ends: a Wayland desktop
application for Linux built on `meridian-toolkit`, and a Jetpack Compose
application for Android phones, tablets and TV.

The project is not affiliated with HDRezka. It talks to the public site the same
way a browser does, and it needs a real account for anything that touches
favorites, history or premium streams.

## Status

Version 0.7.1, usable but young. The Linux desktop client is built on
`meridian-toolkit` and the Android client uses Jetpack Compose. Expect the
provider layer to need maintenance whenever the site changes its markup or its
stream encoding.

## What it does

- Browse the catalog, collections and genre listings, with search, filters and
  search suggestions. Titles from countries named in Settings stay out of
  the listings.
- Open a title for its description, ratings, cast, comments, translator list and
  episode list.
- Sign in, and read and write favorites, watch history and episode notifications
  through the account rather than a local copy.
- Play a stream at a chosen quality with subtitles: through the built-in player
  (modal, in-window mini-player, or detached window) or an external player on
  Linux, and through Media3 on Android.
- Keep playing in a picture-in-picture window on an Android phone when you
  leave the app.
- Resume where playback stopped. Resume positions are stored locally per
  account; everything else is read back from the account.
- Follow the system language. Russian and Ukrainian translations are included.

There is no download subsystem, and none is planned.

## Requirements

Linux desktop:

- Rust 1.93 or newer
- Development headers for `fontconfig`, `libxkbcommon` and `libpipewire-0.3`, plus `clang`/`libclang` and `cmake`
- A Wayland session and a Vulkan 1.3 driver (ICD) for client-side rendering
- `meridian-picture-loader` on `PATH` or in `/usr/libexec` for decoding poster images (`cargo install meridian-picture-loader`)
- `mpv` or another external player (optional; Movo plays streams in its built-in player by default)

Android:

- JDK 17 or 21
- Android SDK platform 37 (`platforms;android-37.0`) and Build Tools 36
- Android NDK 29.0.14206865
- `cargo-ndk`, and the `aarch64-linux-android`, `armv7-linux-androideabi` and
  `x86_64-linux-android` Rust targets

Android 6.0 (API 23) is the minimum supported release. Set `JAVA_HOME` if the JDK is not the default one.

## Packages

Fedora 44, 45 and Rawhide, from the Copr project
[sachesi/software](https://copr.fedorainfracloud.org/coprs/sachesi/software/):

```sh
sudo dnf copr enable sachesi/software
sudo dnf install movo
```

openSUSE Tumbleweed and Slowroll, from the OBS project
[home:sachesi:software](https://build.opensuse.org/project/show/home:sachesi:software); for
Slowroll the address has `openSUSE_Slowroll` in it, and on aarch64 `openSUSE_Factory_ARM`:

```sh
sudo zypper addrepo https://download.opensuse.org/repositories/home:sachesi:software/openSUSE_Tumbleweed/home:sachesi:software.repo
sudo zypper install movo
```

Debian testing and Ubuntu 26.04, from the same OBS project; for Ubuntu the addresses
have `xUbuntu_26.04` in place of `Debian_Testing`:

```sh
sudo install -d /etc/apt/keyrings
curl -fsSL https://download.opensuse.org/repositories/home:sachesi:software/Debian_Testing/Release.key | sudo gpg --dearmor -o /etc/apt/keyrings/sachesi-software.gpg
echo 'deb [signed-by=/etc/apt/keyrings/sachesi-software.gpg] https://download.opensuse.org/repositories/home:sachesi:software/Debian_Testing/ /' | sudo tee /etc/apt/sources.list.d/sachesi-software.list
sudo apt update
sudo apt install movo
```

Arch Linux: the AUR package `movo`, built from
[packaging/aur/PKGBUILD](packaging/aur/PKGBUILD), which each release tag updates.

The same packages are attached to each [release](https://github.com/sachesi/movo/releases),
along with the Android package.

## Build and run

The `justfile` holds every build recipe; `just` on its own lists them.

Desktop:

```sh
just build                                # release build
sudo just install                         # install to /usr/local (or prefix=$HOME/.local)
just run                                  # build and run uninstalled
just check && just test                   # fmt, clippy, metadata validation and tests
```

Android:

```sh
export ANDROID_HOME=/path/to/Android/Sdk
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"

just apk          # debug APK at android/app/build/outputs/apk/debug/app-debug.apk
just apk-check    # unit tests, lint, and both debug APKs
just apk-install  # build and install on a connected device
```

`just apk-release` produces a signed release APK and expects `MOVO_KEYSTORE`,
`MOVO_KEY_ALIAS` and `MOVO_KEYSTORE_PASSWORD` in the environment, and it copies the R8 mapping
file alongside the APK so a crash from that build can be retraced later.

## Layout

```
crates/movo-core              provider engine: session, auth, catalog, streams, storage
crates/movo-desktop           Wayland desktop client (meridian-toolkit, embedded Fluent catalogs)
crates/movo-desktop/data      desktop entry, metainfo and hicolor icons
crates/movo-desktop/locale    English, Russian and Ukrainian Fluent translation catalogs
crates/movo-android           JNI bridge exposing movo-core to the Android app
android/                      Jetpack Compose application
docs/authentication.md        account, session and stored-data contract
```

## Accounts and stored data

Session material is kept in the platform's own store: the Secret Service keyring
on Linux, an Android Keystore-encrypted file on Android. Passwords are never
written to disk. The only account data Movo keeps locally is the playback second
needed to resume a title, because the site exposes no way to read an exact
position back. Favorites, history and watched state live in the account, and
every write is verified by reading the authoritative state back.

`docs/authentication.md` describes the contract in full.

## Limitations

- One provider only (`hdrzk.org`), and the site's markup is not a stable API.
- Tests that talk to the live site are marked `#[ignore]`; run them with
  `cargo test --workspace -- --ignored` when you want to check the provider
  against reality.
- The desktop client requires a Wayland session.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
