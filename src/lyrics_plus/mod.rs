//! Lyrics Plus: several lyrics sources in an order the listener chooses, and
//! how their words are shown.
//!
//! The feature set follows Spicetify's lyrics-plus app. The code is
//! Spotifast's own: it runs natively, without a browser engine, on the same
//! runtime and HTTP client as the rest of the app.

pub mod cache;
pub mod choice;
pub mod local;
pub mod lrcred;
pub mod lyricsfile;
pub mod netease;
pub mod romanize;
pub mod text;
pub mod timing;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::lyrics::Lyrics;
pub use choice::{Answer, Answers, Step, Wish};
pub use timing::Kind;

/// Where lyrics come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// A file the listener loaded for the song, or the song's own file.
    Local,
    Spotify,
    Lrclib,
    Lrcred,
    Netease,
}

impl Source {
    pub const ALL: [Self; 5] = [
        Self::Local,
        Self::Spotify,
        Self::Lrclib,
        Self::Lrcred,
        Self::Netease,
    ];

    /// The service's own name, the same in every language. `Local` has none
    /// and is named by [`text::text`].
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "Local file",
            Self::Spotify => "Spotify",
            Self::Lrclib => "LRCLIB",
            Self::Lrcred => "lrc.red",
            Self::Netease => "Netease",
        }
    }

    /// What the source's cached answers are filed under.
    pub fn id(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Spotify => "spotify",
            Self::Lrclib => "lrclib",
            Self::Lrcred => "lrcred",
            Self::Netease => "netease",
        }
    }
}

/// One row of the source list: its place is its priority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceChoice {
    pub source: Source,
    pub on: bool,
}

/// How much of the lyrics' timing the view uses. Anything but `Auto` is
/// lyrics-plus's "locked in" mode: it stays across songs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Karaoke where there is any, else timed lines, else any words.
    #[default]
    Auto,
    /// Only lyrics that time their words. Nothing else stands in for them.
    Karaoke,
    /// Only timed lyrics. Lights whole lines, even when the words are timed.
    Synced,
    /// Plain text that follows no line.
    Unsynced,
}

impl Mode {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Karaoke, Self::Synced, Self::Unsynced];

    /// `lyrics` with only the timing this mode shows.
    pub fn present(self, mut lyrics: Lyrics) -> Lyrics {
        match self {
            Self::Auto | Self::Karaoke => {}
            Self::Synced => {
                for line in &mut lyrics.lines {
                    line.words.clear();
                }
            }
            Self::Unsynced => {
                for line in &mut lyrics.lines {
                    line.words.clear();
                    line.at_ms = None;
                }
                lyrics.synced = false;
            }
        }
        lyrics
    }
}

/// Where the lines sit across the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
}

impl Alignment {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    pub fn align(self) -> egui::Align {
        match self {
            Self::Left => egui::Align::Min,
            Self::Center => egui::Align::Center,
            Self::Right => egui::Align::Max,
        }
    }
}

/// The text size's limits, as a percentage of the normal size.
pub const FONT_PERCENT: std::ops::RangeInclusive<u32> = 60..=200;
/// How far lyrics may be moved against the music, either way.
pub const MAX_DELAY_MS: i32 = 10_000;
/// What one press of the delay buttons moves.
pub const DELAY_STEP_MS: i32 = 100;
/// How many songs keep a delay, or a source, of their own.
const MAX_TRACKS: usize = 2_000;
/// The revision that put Spotify ahead of the other services.
const SPOTIFY_FIRST: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricsPlusSettings {
    /// Every source once, in the order they are asked.
    pub sources: Vec<SourceChoice>,
    pub mode: Mode,
    /// Show a translation under each line when the source has one.
    pub translation: bool,
    /// Show Korean, Japanese kana and Chinese in Latin letters.
    pub romanization: bool,
    pub alignment: Alignment,
    pub font_percent: u32,
    /// Moves every song's lyrics later (positive) or earlier (negative).
    pub delay_ms: i32,
    /// The same for single songs, on top of `delay_ms`, by the song's URI
    /// and the source of its lyrics. An older file has the URI alone.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub track_delays: BTreeMap<String, i32>,
    /// The source chosen for single songs, by URI, over the best one.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub track_sources: BTreeMap<String, Source>,
    /// The last one-time change this file has had; none in an older file.
    #[serde(default)]
    revision: u32,
}

impl Default for LyricsPlusSettings {
    fn default() -> Self {
        Self {
            sources: Source::ALL
                .into_iter()
                .map(|source| SourceChoice {
                    source,
                    // Netease is unofficial and answers best for Asian
                    // music, so it is asked only once turned on, as in
                    // lyrics-plus.
                    on: source != Source::Netease,
                })
                .collect(),
            mode: Mode::Auto,
            translation: true,
            romanization: false,
            alignment: Alignment::Left,
            font_percent: 100,
            delay_ms: 0,
            track_delays: BTreeMap::new(),
            track_sources: BTreeMap::new(),
            revision: SPOTIFY_FIRST,
        }
    }
}

impl LyricsPlusSettings {
    /// Repairs what a hand-edited or older file may hold: a source listed
    /// twice or not at all, and numbers out of range. An older file also
    /// gets Spotify ahead of the other services, once: its lyrics are timed
    /// to the very recording that plays. Moved after that, it stays put.
    pub fn repair(&mut self) {
        let mut seen = Vec::new();
        self.sources.retain(|choice| {
            let new = !seen.contains(&choice.source);
            seen.push(choice.source);
            new
        });
        for choice in Self::default().sources {
            if !seen.contains(&choice.source) {
                self.sources.push(choice);
            }
        }
        if self.revision < SPOTIFY_FIRST {
            self.revision = SPOTIFY_FIRST;
            let place = |source| self.sources.iter().position(|it| it.source == source);
            let services = self
                .sources
                .iter()
                .position(|it| it.source != Source::Local);
            if let (Some(from), Some(to)) = (place(Source::Spotify), services) {
                let spotify = self.sources.remove(from);
                self.sources.insert(to, spotify);
            }
        }
        self.font_percent = self
            .font_percent
            .clamp(*FONT_PERCENT.start(), *FONT_PERCENT.end());
        self.delay_ms = self.delay_ms.clamp(-MAX_DELAY_MS, MAX_DELAY_MS);
        for delay in self.track_delays.values_mut() {
            *delay = (*delay).clamp(-MAX_DELAY_MS, MAX_DELAY_MS);
        }
    }

    /// The sources to ask, in order.
    pub fn order(&self) -> Vec<Source> {
        self.sources
            .iter()
            .filter(|choice| choice.on)
            .map(|choice| choice.source)
            .collect()
    }

    /// Moves the source at `index` one place up or down.
    pub fn move_source(&mut self, index: usize, up: bool) {
        let other = if up {
            index.checked_sub(1)
        } else {
            Some(index + 1)
        };
        if let Some(other) = other
            && index < self.sources.len()
            && other < self.sources.len()
        {
            self.sources.swap(index, other);
        }
    }

    /// How the lyrics of the song at `uri` are to be chosen.
    pub fn wish(&self, uri: &str) -> Wish {
        Wish {
            order: self.order(),
            mode: self.mode,
            pick: self.track_sources.get(uri).copied(),
        }
    }

    /// Chooses a song's source, or leaves it to the mode again.
    pub fn set_track_source(&mut self, uri: &str, source: Option<Source>) {
        match source {
            None => {
                self.track_sources.remove(uri);
            }
            Some(source) => {
                if self.track_sources.contains_key(uri) || self.track_sources.len() < MAX_TRACKS {
                    self.track_sources.insert(uri.to_owned(), source);
                }
            }
        }
    }

    /// A song's own delay with the lyrics of `source`. Every source times a
    /// song its own way, so the delay one needs would spoil another.
    pub fn track_delay(&self, uri: &str, source: Option<Source>) -> i32 {
        source
            .and_then(|source| self.track_delays.get(&delay_key(uri, source)))
            .or_else(|| self.track_delays.get(uri))
            .copied()
            .unwrap_or(0)
    }

    /// Sets a song's own delay with the lyrics of `source`; none at all when
    /// it is zero.
    pub fn set_track_delay(&mut self, uri: &str, source: Source, delay_ms: i32) {
        let delay_ms = delay_ms.clamp(-MAX_DELAY_MS, MAX_DELAY_MS);
        // From before the sources had their own, for whichever it was.
        self.track_delays.remove(uri);
        let key = delay_key(uri, source);
        if delay_ms == 0 {
            self.track_delays.remove(&key);
        } else if self.track_delays.contains_key(&key) || self.track_delays.len() < MAX_TRACKS {
            self.track_delays.insert(key, delay_ms);
        }
    }

    fn total_delay(&self, uri: &str, source: Option<Source>) -> i64 {
        i64::from(self.delay_ms) + i64::from(self.track_delay(uri, source))
    }

    /// Where in the lyrics of `source` the song at `position_ms` is.
    pub fn lyrics_position(&self, uri: &str, source: Option<Source>, position_ms: u32) -> u32 {
        (i64::from(position_ms) - self.total_delay(uri, source)).clamp(0, i64::from(u32::MAX))
            as u32
    }

    /// Where in the song the lyrics' `at_ms` is: a click on a line seeks
    /// there. The inverse of [`Self::lyrics_position`].
    pub fn song_position(&self, uri: &str, source: Option<Source>, at_ms: u32) -> u32 {
        (i64::from(at_ms) + self.total_delay(uri, source)).clamp(0, i64::from(u32::MAX)) as u32
    }

    pub fn font_scale(&self) -> f32 {
        self.font_percent as f32 / 100.0
    }
}

/// What a song's delay with the lyrics of one source is kept under. No URI
/// has a space.
fn delay_key(uri: &str, source: Source) -> String {
    format!("{uri} {}", source.id())
}

/// Lyrics with where they came from and what else the source knew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub source: Source,
    pub lyrics: Lyrics,
    /// A translation for each line, empty where there is none. Empty as a
    /// whole when the source has no translation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub translation: Vec<String>,
}

impl Found {
    pub fn new(source: Source, lyrics: Lyrics) -> Self {
        Self {
            source,
            lyrics,
            translation: Vec::new(),
        }
    }
}

/// What a view draws beside the words: where they came from, and the small
/// line under each of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extras {
    pub source: Option<Source>,
    pub translation: Vec<String>,
    /// Each line in Latin letters, empty where it already is.
    pub romanized: Vec<String>,
}

impl Extras {
    pub fn of(found: &Found) -> Self {
        Self {
            source: Some(found.source),
            translation: found.translation.clone(),
            romanized: romanize::lines(&found.lyrics),
        }
    }

    pub fn has_translation(&self) -> bool {
        self.translation.iter().any(|line| !line.is_empty())
    }

    pub fn has_romanization(&self) -> bool {
        self.romanized.iter().any(|line| !line.is_empty())
    }

    /// The small lines to draw under the line at `index`, the reading before
    /// the meaning.
    pub fn under(&self, index: usize, settings: &LyricsPlusSettings) -> Vec<&str> {
        [
            (settings.romanization, &self.romanized),
            (settings.translation, &self.translation),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .filter_map(|(_, lines)| lines.get(index))
        .map(String::as_str)
        .filter(|line| !line.is_empty())
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::{Line, Word};

    fn worded() -> Lyrics {
        Lyrics {
            lines: vec![Line {
                at_ms: Some(1_000),
                text: "Two words".into(),
                words: vec![
                    Word {
                        at_ms: 1_000,
                        start: 0,
                    },
                    Word {
                        at_ms: 1_400,
                        start: 4,
                    },
                ],
            }],
            synced: true,
            instrumental: false,
        }
    }

    #[test]
    fn a_mode_shows_only_the_timing_it_names() {
        let lyrics = worded();
        assert_eq!(Mode::Karaoke.present(lyrics.clone()), lyrics);
        let synced = Mode::Synced.present(lyrics.clone());
        assert!(synced.synced && synced.lines[0].words.is_empty());
        assert_eq!(synced.active_line(1_100), Some(0));
        let unsynced = Mode::Unsynced.present(lyrics);
        assert!(!unsynced.synced && unsynced.lines[0].at_ms.is_none());
        assert_eq!(unsynced.active_line(1_100), None);
    }

    #[test]
    fn delays_add_up_and_a_click_undoes_them() {
        let mut settings = LyricsPlusSettings {
            delay_ms: 300,
            ..Default::default()
        };
        let (a, b) = ("spotify:track:a", "spotify:track:b");
        let lrclib = Some(Source::Lrclib);
        settings.set_track_delay(a, Source::Lrclib, -1_000);
        assert_eq!(settings.lyrics_position(a, lrclib, 5_000), 5_700);
        assert_eq!(settings.song_position(a, lrclib, 5_700), 5_000);
        assert_eq!(settings.lyrics_position(b, lrclib, 5_000), 4_700);
        assert_eq!(settings.lyrics_position(b, None, 100), 0);
        // Spotify's lyrics of the same song need no such help.
        assert_eq!(settings.track_delay(a, Some(Source::Spotify)), 0);
        settings.set_track_delay(a, Source::Lrclib, 0);
        assert!(settings.track_delays.is_empty());
    }

    /// A delay from before each source had its own holds for all of them
    /// until it is changed.
    #[test]
    fn an_older_delay_is_kept_until_it_is_set_again() {
        let mut settings: LyricsPlusSettings =
            serde_json::from_str(r#"{"track_delays":{"spotify:track:a":700}}"#).unwrap();
        let delay = |settings: &LyricsPlusSettings, source| {
            settings.track_delay("spotify:track:a", Some(source))
        };
        assert_eq!(delay(&settings, Source::Spotify), 700);
        assert_eq!(delay(&settings, Source::Lrclib), 700);
        settings.set_track_delay("spotify:track:a", Source::Lrclib, 800);
        assert_eq!(delay(&settings, Source::Spotify), 0);
        assert_eq!(delay(&settings, Source::Lrclib), 800);
    }

    #[test]
    fn a_song_keeps_the_source_chosen_for_it() {
        let mut settings = LyricsPlusSettings::default();
        let pick = |settings: &LyricsPlusSettings, uri: &str| settings.wish(uri).pick;
        settings.set_track_source("spotify:track:a", Some(Source::Lrcred));
        let text = serde_json::to_string(&settings).unwrap();
        settings = serde_json::from_str(&text).unwrap();
        settings.repair();
        assert_eq!(pick(&settings, "spotify:track:a"), Some(Source::Lrcred));
        assert_eq!(pick(&settings, "spotify:track:b"), None);
        assert_eq!(settings.wish("spotify:track:b").order, settings.order());
        settings.set_track_source("spotify:track:a", None);
        assert!(settings.track_sources.is_empty());
    }

    /// A file from before Spotify was preferred may have it further down.
    /// It goes up once, and where it is moved after that is respected.
    #[test]
    fn spotify_goes_ahead_of_the_other_services_once() {
        let mut settings: LyricsPlusSettings = serde_json::from_str(
            r#"{"sources":[{"source":"local","on":true},{"source":"lrclib","on":true},
                {"source":"lrcred","on":false},{"source":"spotify","on":true},
                {"source":"netease","on":false}]}"#,
        )
        .unwrap();
        let order = |settings: &LyricsPlusSettings| -> Vec<Source> {
            settings.sources.iter().map(|it| it.source).collect()
        };
        settings.repair();
        assert_eq!(order(&settings), Source::ALL);
        assert!(!settings.sources[3].on, "what is off stays off");

        settings.move_source(1, false);
        let moved = order(&settings);
        assert_eq!(moved[1..3], [Source::Lrclib, Source::Spotify]);
        let text = serde_json::to_string(&settings).unwrap();
        settings = serde_json::from_str(&text).unwrap();
        settings.repair();
        assert_eq!(order(&settings), moved);
    }

    #[test]
    fn a_damaged_source_list_is_repaired_without_losing_its_order() {
        let mut settings: LyricsPlusSettings = serde_json::from_str(
            r#"{"sources":[{"source":"lrcred","on":true},{"source":"lrcred","on":false},
                {"source":"spotify","on":false}],"font_percent":9000,"delay_ms":-99999}"#,
        )
        .unwrap();
        settings.repair();
        let order: Vec<Source> = settings.sources.iter().map(|c| c.source).collect();
        assert_eq!(order[..2], [Source::Spotify, Source::Lrcred]);
        assert_eq!(order.len(), Source::ALL.len());
        assert!(!settings.sources[0].on && settings.sources[1].on);
        assert_eq!(settings.font_percent, 200);
        assert_eq!(settings.delay_ms, -MAX_DELAY_MS);
        settings.move_source(0, true);
        settings.move_source(4, false);
        assert_eq!(settings.sources[0].source, Source::Spotify);
        settings.move_source(0, false);
        assert_eq!(settings.sources[0].source, Source::Lrcred);
    }

    #[test]
    fn netease_waits_to_be_turned_on() {
        let settings = LyricsPlusSettings::default();
        assert!(!settings.order().contains(&Source::Netease));
        assert_eq!(settings.order()[0], Source::Local);
    }

    /// Asks the real services for one well-known song and says what came
    /// back: its shape, never its words. Needs the network, so it is run by
    /// hand and by CI, where a failure is only a warning:
    /// `cargo test --lib live_sources -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "asks the real lyrics services"]
    async fn live_sources_still_answer() {
        let http = crate::http::plain_builder().build().unwrap();
        let query = crate::lyrics::Query {
            artist: "Rick Astley".into(),
            title: "Never Gonna Give You Up".into(),
            album: "Whenever You Need Somebody".into(),
            duration_ms: 213_573,
        };
        let cache = std::env::temp_dir().join(format!("spotifast-live-{}", std::process::id()));
        let plain = |found: Option<Lyrics>| found.map(|it| Found::new(Source::Local, it));
        let answers = [
            (
                Source::Lrclib,
                crate::lyrics::fetch(&http, &cache, &query).await.map(plain),
            ),
            (
                Source::Lrcred,
                lrcred::fetch(&http, &query).await.map(plain),
            ),
            (Source::Netease, netease::fetch(&http, &query).await),
        ];
        let _ = std::fs::remove_dir_all(&cache);
        let mut silent = Vec::new();
        for (source, answer) in answers {
            match answer {
                Ok(Some(found)) => println!(
                    "{}: {} lines, synced {}, timed words {}, translated {}",
                    source.name(),
                    found.lyrics.lines.len(),
                    found.lyrics.synced,
                    found.lyrics.lines.iter().any(|line| !line.words.is_empty()),
                    !found.translation.is_empty(),
                ),
                Ok(None) => {
                    println!("{}: nothing found", source.name());
                    silent.push(source);
                }
                Err(error) => {
                    println!("{}: {error:#}", source.name());
                    silent.push(source);
                }
            }
        }
        assert!(silent.is_empty(), "no lyrics from {silent:?}");
    }
}
