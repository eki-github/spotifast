<p align="center">
  <img src="packaging/icons/spotifast.svg" width="76" alt="">
</p>

<h1 align="center">Spotifast Tweaks</h1>

<p align="center">
  An unofficial fork of <a href="https://github.com/crmne/spotifast">Spotifast</a>, the native Spotify client in Rust,<br>
  with the features of Spicetify's <a href="https://github.com/spicetify/cli/tree/main/CustomApps/lyrics-plus">lyrics-plus</a> built in. For Windows and Linux.
</p>

## What this fork adds

| Feature | How it works |
| --- | --- |
| **Lyrics sources** | Local file, Spotify, LRCLIB, lrc.red and Netease. Turn them on or off and order them in **Settings → Lyrics**. Netease is off by default. For the playing song, change the source in **⋯ → Lyrics from …**: the list shows what each of them has, and the choice is remembered. |
| **Karaoke** | Each word lights up at once, right when it is sung. Needs a source that times words (mostly LRCLIB and lrc.red, rarely Netease). |
| **Modes** | Auto prefers karaoke, then synced lyrics, Spotify's first. Karaoke and synced show only lyrics timed that way, and say so when a song has none. There is plain text too. The chosen mode stays for the next songs. |
| **Timing check** | Lyrics from other services are held against the line times of Spotify's. A constant offset is corrected, and when they drift apart, Auto stays with Spotify. When Spotify plays another release of a song than the one listed, lyrics are looked up for the one that plays. |
| **Translation** | Under each line when the source has one. Today only Netease does, in Chinese. |
| **Romanization** | Korean, Japanese kana and Chinese (pinyin). |
| **Delay** | For all songs, and for one song, with each source on its own. |
| **Your own files** | Load an `.lrc`, `.txt` or Lyricsfile (`.yaml`) for the playing song. |
| **Look** | Text size and alignment, in the panel and in full screen. |
| **Narrow library** | Clicking the Library icon collapses the sidebar to a strip of covers, and clicking it again opens it. |

The options for the playing song are under **⋯** in the header of the lyrics panel.

## What it leaves out

- **Genius.** lyrics-plus itself disables it on current Spotify versions.
- **Readings for kanji, and furigana.** Both need a large dictionary. Kanji stay as they are; only kana are romanized.
- **Simplified and Traditional Chinese conversion**, search in the lyrics, the compact view and custom colours. Colours come from Spotifast's theme.
- **Spicetify extensions.** This is no extension engine: the features are written anew in Rust, so Spicetify's JavaScript does not run here.

## Install

Download a package from the [releases](https://github.com/eki-github/spotifast/releases).

**Windows (x64):** run `spotifast-tweaks-x86_64-pc-windows-msvc-setup.exe`. It needs no administrator rights, adds Spotifast Tweaks to the Start menu, and lists it under **Settings → Apps** for removal. It installs beside an original Spotifast: on the first start it copies the original's settings and sign-in into its own folder, and leaves the original as it is. To update, run the newer setup program.

Without installing, extract the `.zip` to a folder you can write to and run `spotifast.exe`. Keep `spotifast-portable.txt` beside it, so settings stay in that folder. To move from the `.zip` to the setup program with your settings, choose that same folder in it. Neither file is signed, so SmartScreen may warn: choose **More info → Run anyway**.

**Linux (x64, glibc 2.39 or newer, such as Ubuntu 24.04):** extract the `.tar.gz` and run `install-linux.sh` from it. It installs for your user only; `--uninstall` removes it. On Linux it shares its settings with an original Spotifast.

**First start:** Spotify asks for a one-time registration, as in the original. It takes about two minutes, and the sign-in screen shows these steps:

1. Open [developer.spotify.com/dashboard](https://developer.spotify.com/dashboard) and click **Create app**. Any name will do.
2. Under **Redirect URIs**, add exactly `http://127.0.0.1:8989/login`.
3. Tick **Web API**, accept the terms and save.
4. Paste the **Client ID** into the app and sign in.

Registering, and playing on the computer, need Spotify Premium, as in the original. This fork does not update itself: **Check for updates** opens the releases page.

## Build

Rust is pinned in `rust-toolchain.toml`. On Ubuntu:

```bash
sudo apt install build-essential cmake libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

```bash
cargo build --release
```

On Windows, install the Visual Studio C++ build tools. MilkDrop also needs CMake, LLVM and GLEW from vcpkg; leave it out with `cargo build --release --no-default-features --features soloist-native-audio`.

The lyrics code is in [`src/lyrics_plus/`](src/lyrics_plus) and [`src/ui/lyrics_plus.rs`](src/ui/lyrics_plus.rs). The collapsed sidebar is in [`src/ui/sidebar.rs`](src/ui/sidebar.rs). Everything else is upstream's; its [documentation](https://spotifast.rocks) applies.

## Credits and license

Spotifast is by [Carmine Paolino](https://github.com/crmne) and contributors, under the [MIT license](LICENSE), which also covers this fork. The features follow lyrics-plus by the [Spicetify](https://github.com/spicetify/cli) team; none of its code is used. Please report problems with this fork [here](https://github.com/eki-github/spotifast/issues), not to Spotifast.

Not affiliated with Spotify, Spotifast or Spicetify. Lyrics belong to their owners and come from the services named above; this repository contains none.
