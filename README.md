<p align="center">
  <img src="packaging/icons/spotifast.svg" width="76" alt="">
</p>

<h1 align="center">Spotifast Lyrics Plus</h1>

<p align="center">
  An unofficial fork of <a href="https://github.com/crmne/spotifast">Spotifast</a>, the native Spotify client in Rust,<br>
  with the features of Spicetify's <a href="https://github.com/spicetify/cli/tree/main/CustomApps/lyrics-plus">lyrics-plus</a> built in. For Windows and Linux.
</p>

**[Polski](#polski)** · **[English](#english)**

## Polski

### Co dodaje ten fork

| Funkcja | Jak działa |
| --- | --- |
| **Źródła tekstów** | Plik lokalny, Spotify, LRCLIB, lrc.red i Netease. W **Ustawieniach → Tekst** włączasz je, wyłączasz i ustawiasz kolejność. Netease jest domyślnie wyłączone. Dla granego utworu źródło zmienisz w **⋯ → Tekst z: …**: lista pokazuje, co każde z nich ma, a wybór zostaje zapamiętany. |
| **Karaoke** | Każde słowo zapala się od razu, w chwili, gdy trzeba je zaśpiewać. Potrzebuje źródła z synchronizacją co słowo (głównie LRCLIB i lrc.red, rzadko Netease). |
| **Tryby** | Auto wybiera karaoke, a gdy go nie ma, tekst zsynchronizowany, najpierw ze Spotify. Karaoke i zsynchronizowany pokazują tylko teksty z taką synchronizacją, a gdy utwór jej nie ma, zobaczysz o tym informację. Jest też zwykły tekst. Wybrany tryb zostaje dla kolejnych utworów. |
| **Kontrola synchronizacji** | Teksty z innych serwisów są porównywane z czasami wersów ze Spotify. Stałe przesunięcie jest poprawiane, a gdy tekst się rozjeżdża, Auto zostaje przy Spotify. Jeśli Spotify gra inne wydanie utworu niż to z listy, tekst jest szukany dla tego, które gra. |
| **Tłumaczenie** | Pod każdym wersem, gdy źródło je ma. Dziś ma je tylko Netease, po chińsku. |
| **Zapis łaciński** | Koreański, japońska kana i chiński (pinyin). |
| **Opóźnienie** | Wspólne dla wszystkich utworów i osobne dla utworu, dla każdego źródła inne. |
| **Własne pliki** | Wczytaj `.lrc`, `.txt` albo Lyricsfile (`.yaml`) dla granego utworu. |
| **Wygląd** | Rozmiar tekstu i wyrównanie, w panelu i na pełnym ekranie. |
| **Wąska biblioteka** | Kliknięcie ikony biblioteki zwija panel boczny do paska z samymi okładkami, a drugie go rozwija. |

Opcje dla granego utworu są pod przyciskiem **⋯** w nagłówku panelu z tekstem.

### Czego nie ma

- **Genius.** W samym lyrics-plus jest wyłączony na obecnych wersjach Spotify.
- **Odczyt kanji i furigana.** Wymagają dużego słownika. Kanji zostają bez zmian, zapis łaciński dostaje tylko kana.
- **Zamiana chińskiego uproszczonego i tradycyjnego**, wyszukiwarka w tekście, widok kompaktowy oraz własne kolory. Kolory pochodzą z motywu Spotifast.
- **Dodatki Spicetify.** To nie jest silnik dodatków: funkcje lyrics-plus są napisane od nowa w Ruście, więc pliki JavaScript ze Spicetify tu nie działają.

### Instalacja

Pobierz paczkę z [wydań](https://github.com/eki-github/spotifast-lyrics-plus/releases).

**Windows (x64):** rozpakuj `.zip` do dowolnego folderu z prawem zapisu i uruchom `spotifast.exe`. Zostaw obok plik `spotifast-portable.txt`: dzięki niemu ustawienia trafiają do tego samego folderu. Plik nie jest podpisany, więc SmartScreen może pokazać ostrzeżenie.

**Linux (x64, glibc 2.39 lub nowsze, np. Ubuntu 24.04):**

```bash
tar xzf spotifast-lyrics-plus-x86_64-unknown-linux-gnu.tar.gz
```

```bash
./spotifast-lyrics-plus-x86_64-unknown-linux-gnu/install-linux.sh
```

**Pierwsze uruchomienie:** Spotify wymaga jednorazowej rejestracji, tak samo jak w oryginale. Trwa około dwóch minut, a program pokazuje te kroki na ekranie logowania:

1. Na [developer.spotify.com/dashboard](https://developer.spotify.com/dashboard) kliknij **Create app**. Nazwa może być dowolna.
2. W **Redirect URIs** wpisz dokładnie `http://127.0.0.1:8989/login`.
3. Zaznacz **Web API**, zaakceptuj warunki i zapisz.
4. Wklej **Client ID** w programie i zaloguj się.

Rejestracja i odtwarzanie na komputerze wymagają Spotify Premium, tak jak w oryginale. Ten fork nie aktualizuje się sam. **Sprawdź aktualizacje** otwiera stronę z wydaniami.

## English

### What this fork adds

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

### What it leaves out

- **Genius.** lyrics-plus itself disables it on current Spotify versions.
- **Readings for kanji, and furigana.** Both need a large dictionary. Kanji stay as they are; only kana are romanized.
- **Simplified and Traditional Chinese conversion**, search in the lyrics, the compact view and custom colours. Colours come from Spotifast's theme.
- **Spicetify extensions.** This is no extension engine: the features are written anew in Rust, so Spicetify's JavaScript does not run here.

### Install

Download a package from the [releases](https://github.com/eki-github/spotifast-lyrics-plus/releases).

**Windows (x64):** extract the `.zip` to a folder you can write to and run `spotifast.exe`. Keep `spotifast-portable.txt` beside it, so settings stay in that folder. The file is not signed, so SmartScreen may warn about it.

**Linux (x64, glibc 2.39 or newer, such as Ubuntu 24.04):** extract the `.tar.gz` and run `install-linux.sh` from it. It installs for your user only; `--uninstall` removes it.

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

Spotifast is by [Carmine Paolino](https://github.com/crmne) and contributors, under the [MIT license](LICENSE), which also covers this fork. The features follow lyrics-plus by the [Spicetify](https://github.com/spicetify/cli) team; none of its code is used. Please report problems with this fork [here](https://github.com/eki-github/spotifast-lyrics-plus/issues), not to Spotifast.

Not affiliated with Spotify, Spotifast or Spicetify. Lyrics belong to their owners and come from the services named above; this repository contains none.
