//! Which source's lyrics a view shows.
//!
//! Everything the sources say about the playing song is kept while it plays,
//! and [`Answers::next`] alone decides what to make of it: the backend asks
//! it whom to ask next, and the app, after a change of mode or source,
//! whether anybody needs to be asked at all. The same answers always make
//! for the same choice.

use std::collections::BTreeMap;

use super::timing::{self, Kind};
use super::{Found, Mode, Source};
use crate::lyrics::Lyrics;

/// How a song's lyrics are to be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wish {
    /// The sources that may be asked, the preferred ones first.
    pub order: Vec<Source>,
    pub mode: Mode,
    /// The source the listener chose for this very song.
    pub pick: Option<Source>,
}

/// What the sources had between them, for the mode they were asked in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Found(Found),
    /// Somebody has the words, but nobody times them the way the mode shows.
    OtherTiming,
    Nothing,
}

/// What to do about the answers so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nobody left to ask could change this.
    Settled(Answer),
    /// Ask this source, and show the best there is until it answers.
    Ask(Source, Option<Found>),
}

/// How lyrics fit a mode, the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// The source says there are no words. Anybody who has some is right.
    Wordless,
    /// Not timed the way the mode shows, so it shows none of them.
    Other,
    /// They will do while nobody has better.
    Fair,
    Good,
    /// Nobody else needs to be asked.
    Full,
}

impl Mode {
    fn fit(self, kind: Kind) -> Fit {
        match (self, kind) {
            (_, Kind::Instrumental) => Fit::Wordless,
            (Self::Unsynced, _) => Fit::Full,
            (Self::Auto | Self::Karaoke, Kind::Words) => Fit::Full,
            (Self::Synced, Kind::Words | Kind::Lines) => Fit::Full,
            // Auto alone makes do with less than it looks for.
            (Self::Auto, Kind::Lines) => Fit::Good,
            (Self::Auto, Kind::Plain) => Fit::Fair,
            (Self::Karaoke | Self::Synced, _) => Fit::Other,
        }
    }

    /// Whether this mode shows lyrics of this kind.
    pub fn shows(self, kind: Kind) -> bool {
        self.fit(kind) > Fit::Other
    }
}

/// Everything the sources have said about one song.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// `None` is a song the source does not know. One that could not be
    /// asked is not here at all.
    heard: BTreeMap<Source, Option<Found>>,
    /// The listener loaded a file for the song, which `Source::Local` has.
    pub own_file: bool,
}

impl Answers {
    /// Notes what `source` has for the song.
    pub fn hear(&mut self, source: Source, found: Option<Found>) {
        self.heard.insert(source, found);
    }

    /// Forgets what `source` said, so that it is asked again.
    pub fn forget(&mut self, source: Source) {
        self.heard.remove(&source);
    }

    pub fn heard(&self, source: Source) -> bool {
        self.heard.contains_key(&source)
    }

    /// What `source` has: `None` until it has answered, `Some(None)` for a
    /// song it does not know.
    pub fn kind(&self, source: Source) -> Option<Option<Kind>> {
        let found = self.heard.get(&source)?;
        Some(found.as_ref().map(|found| Kind::of(&found.lyrics)))
    }

    /// What to show for `wish`, or whom to ask first.
    pub fn next(&self, wish: &Wish) -> Step {
        let allowed = |source: &Source| wish.order.contains(source);
        let pick = wish.pick.filter(allowed);
        // The source chosen for this song goes over everything below, and
        // as it is: it was chosen over what the rest would make of it. With
        // nothing the mode shows, it is no better than the others.
        if let Some(found) = pick.and_then(|pick| self.found(pick))
            && wish.mode.shows(Kind::of(&found.lyrics))
        {
            return Step::Settled(Answer::Found(found.clone()));
        }
        // So does a file that was loaded to be seen, unless the mode asks
        // for something it may not be.
        if pick.is_none()
            && self.own_file
            && wish.mode == Mode::Auto
            && allowed(&Source::Local)
            && let Some(found) = self.found(Source::Local)
        {
            return Step::Settled(Answer::Found(found.clone()));
        }

        // Spotify's times are what the others are held against.
        let spotify = self
            .found(Source::Spotify)
            .filter(|found| allowed(&found.source) && found.lyrics.synced)
            .map(|found| &found.lyrics);
        let mut best: Option<(Fit, Found)> = None;
        let mut unheard = None;
        for source in &wish.order {
            let Some(answer) = self.heard.get(source) else {
                unheard = unheard.or(Some(*source));
                continue;
            };
            let Some(found) = answer else { continue };
            let (fit, found) = judge(found, spotify, wish.mode);
            // Strictly better: between equals the earlier source wins.
            if best.as_ref().is_none_or(|(held, _)| fit > *held) {
                best = Some((fit, found));
            }
            if fit == Fit::Full {
                break;
            }
        }
        // A file is at hand and may settle it, and Spotify's times are
        // needed to judge the rest by, so these come before their turn.
        let timed = wish.mode != Mode::Unsynced;
        let first = [pick, Some(Source::Local), timed.then_some(Source::Spotify)]
            .into_iter()
            .flatten()
            .find(|source| allowed(source) && !self.heard(*source));
        match (first.or(unheard), best) {
            (Some(source), best) => {
                let shown = best.filter(|(fit, _)| *fit > Fit::Other);
                Step::Ask(source, shown.map(|(_, found)| found))
            }
            (None, None) => Step::Settled(Answer::Nothing),
            (None, Some((Fit::Other, _))) => Step::Settled(Answer::OtherTiming),
            (None, Some((_, found))) => Step::Settled(Answer::Found(found)),
        }
    }

    fn found(&self, source: Source) -> Option<&Found> {
        self.heard.get(&source)?.as_ref()
    }
}

/// How `found` fits `mode`, and `found` in step with Spotify's lines. Lyrics
/// that come at other times than those are worse than they are, whatever
/// else they time.
fn judge(found: &Found, spotify: Option<&Lyrics>, mode: Mode) -> (Fit, Found) {
    let fit = mode.fit(Kind::of(&found.lyrics));
    let held_against = spotify.filter(|_| {
        mode != Mode::Unsynced
            && fit > Fit::Other
            && found.lyrics.synced
            // A file belongs to the song as it is, and Spotify agrees with
            // itself.
            && !matches!(found.source, Source::Local | Source::Spotify)
    });
    let Some(spotify) = held_against else {
        return (fit, found.clone());
    };
    match timing::in_step(spotify, &found.lyrics) {
        Some(lyrics) => (
            fit,
            Found {
                lyrics,
                ..found.clone()
            },
        ),
        None => (fit.min(Fit::Fair), found.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::from_text;

    const ORDER: [Source; 4] = [
        Source::Local,
        Source::Spotify,
        Source::Lrclib,
        Source::Lrcred,
    ];

    fn wish(mode: Mode) -> Wish {
        Wish {
            order: ORDER.to_vec(),
            mode,
            pick: None,
        }
    }

    /// Six made-up lines, `late` milliseconds late and `slow` percent slower.
    fn text(kind: Kind, late: u32, slow: u32) -> Lyrics {
        let mut lrc = String::new();
        for (index, line) in [
            "The first line of it",
            "and then a second one",
            "with a different tail",
            "Now the middle begins",
            "Nobody saw this coming",
            "and that is the end",
        ]
        .iter()
        .enumerate()
        {
            let at = (10_000 + index as u32 * 5_000) * (100 + slow) / 100 + late;
            let stamp =
                |at: u32| format!("{:02}:{:02}.{:03}", at / 60_000, at / 1000 % 60, at % 1000);
            lrc += &match kind {
                Kind::Plain => format!("{line}\n"),
                Kind::Lines => format!("[{}]{line}\n", stamp(at)),
                Kind::Words => {
                    let (first, rest) = line.split_once(' ').unwrap();
                    format!(
                        "[{0}]<{0}>{first} <{1}>{rest}\n",
                        stamp(at),
                        stamp(at + 400)
                    )
                }
                Kind::Instrumental => {
                    return Lyrics {
                        instrumental: true,
                        ..Lyrics::default()
                    };
                }
            };
        }
        from_text(&lrc).unwrap()
    }

    fn answers(heard: &[(Source, Option<Kind>)]) -> Answers {
        let mut answers = Answers::default();
        for (source, kind) in heard {
            let found = kind.map(|kind| Found::new(*source, text(kind, 0, 0)));
            answers.hear(*source, found);
        }
        answers
    }

    /// Whose lyrics are shown once everybody has answered.
    fn shown(answers: &Answers, wish: &Wish) -> Result<Source, Answer> {
        match answers.next(wish) {
            Step::Settled(Answer::Found(found)) => Ok(found.source),
            Step::Settled(other) => Err(other),
            Step::Ask(source, _) => panic!("{source:?} still needs to be asked"),
        }
    }

    use Kind::{Instrumental, Lines, Plain, Words};
    use Source::{Local, Lrclib, Lrcred, Spotify};

    /// The report that brought this about: Spotify's lines in Auto, none in
    /// Karaoke, and back in Auto the lines of another service.
    #[test]
    fn going_to_karaoke_and_back_shows_what_it_showed_before() {
        let heard = answers(&[
            (Local, None),
            (Spotify, Some(Lines)),
            (Lrclib, Some(Lines)),
            (Lrcred, None),
        ]);
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Spotify));
        assert_eq!(
            shown(&heard, &wish(Mode::Karaoke)),
            Err(Answer::OtherTiming)
        );
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Spotify));
    }

    #[test]
    fn auto_wants_karaoke_then_lines_then_anything() {
        let all = [
            (Local, None),
            (Spotify, Some(Lines)),
            (Lrclib, Some(Plain)),
            (Lrcred, Some(Words)),
        ];
        assert_eq!(shown(&answers(&all), &wish(Mode::Auto)), Ok(Lrcred));
        let mut without = all;
        without[3].1 = None;
        assert_eq!(shown(&answers(&without), &wish(Mode::Auto)), Ok(Spotify));
        without[1].1 = None;
        assert_eq!(shown(&answers(&without), &wish(Mode::Auto)), Ok(Lrclib));
        without[2].1 = None;
        assert_eq!(
            shown(&answers(&without), &wish(Mode::Auto)),
            Err(Answer::Nothing)
        );
    }

    #[test]
    fn the_other_modes_settle_for_nothing_else() {
        let heard = answers(&[
            (Local, Some(Plain)),
            (Spotify, Some(Lines)),
            (Lrclib, Some(Words)),
            (Lrcred, Some(Words)),
        ]);
        assert_eq!(shown(&heard, &wish(Mode::Karaoke)), Ok(Lrclib));
        assert_eq!(shown(&heard, &wish(Mode::Synced)), Ok(Spotify));
        assert_eq!(shown(&heard, &wish(Mode::Unsynced)), Ok(Local));
        let plain = answers(&[
            (Local, Some(Plain)),
            (Spotify, None),
            (Lrclib, None),
            (Lrcred, None),
        ]);
        for mode in [Mode::Karaoke, Mode::Synced] {
            assert_eq!(shown(&plain, &wish(mode)), Err(Answer::OtherTiming));
        }
        assert_eq!(shown(&plain, &wish(Mode::Auto)), Ok(Local));
    }

    /// Asked in the order they are preferred, and no further than needed.
    #[test]
    fn nobody_is_asked_who_could_not_change_the_choice() {
        let asks = |answers: &Answers, wish: &Wish| match answers.next(wish) {
            Step::Ask(source, shown) => Some((source, shown.map(|found| found.source))),
            Step::Settled(_) => None,
        };
        let auto = wish(Mode::Auto);
        let mut heard = Answers::default();
        assert_eq!(asks(&heard, &auto), Some((Local, None)));
        heard.hear(Local, None);
        assert_eq!(asks(&heard, &auto), Some((Spotify, None)));
        heard.hear(Spotify, Some(Found::new(Spotify, text(Lines, 0, 0))));
        // Spotify's lines are on show while the others are asked for karaoke.
        assert_eq!(asks(&heard, &auto), Some((Lrclib, Some(Spotify))));
        assert_eq!(asks(&heard, &wish(Mode::Synced)), None);
        assert_eq!(asks(&heard, &wish(Mode::Karaoke)), Some((Lrclib, None)));
        heard.hear(Lrclib, Some(Found::new(Lrclib, text(Words, 0, 0))));
        assert_eq!(asks(&heard, &auto), None, "lrc.red is no better");

        // Spotify's times are needed even where it is not preferred.
        let mut last = auto.clone();
        last.order = vec![Lrclib, Lrcred, Spotify];
        assert_eq!(asks(&Answers::default(), &last), Some((Spotify, None)));
        last.mode = Mode::Unsynced;
        assert_eq!(asks(&Answers::default(), &last), Some((Lrclib, None)));
        last.order.clear();
        assert_eq!(
            Answers::default().next(&last),
            Step::Settled(Answer::Nothing)
        );
    }

    #[test]
    fn karaoke_has_to_keep_time_with_spotify() {
        let mut heard = answers(&[
            (Local, None),
            (Spotify, Some(Lines)),
            (Lrclib, None),
            (Lrcred, None),
        ]);
        // Another recording: Spotify's lines are better than that.
        heard.hear(Lrclib, Some(Found::new(Lrclib, text(Words, 0, 30))));
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Spotify));
        // Whoever asks for karaoke gets the only one there is.
        assert_eq!(shown(&heard, &wish(Mode::Karaoke)), Ok(Lrclib));
        // One that keeps time goes over it, late as a whole or not.
        heard.hear(Lrcred, Some(Found::new(Lrcred, text(Words, 3_000, 0))));
        for mode in [Mode::Auto, Mode::Karaoke] {
            let Step::Settled(Answer::Found(found)) = heard.next(&wish(mode)) else {
                panic!("everybody has answered");
            };
            assert_eq!(found.source, Lrcred, "{mode:?}");
            assert_eq!(found.lyrics.lines[0].at_ms, Some(10_000), "{mode:?}");
            assert_eq!(found.lyrics.lines[0].words[1].at_ms, 10_400);
        }
        // Without Spotify there is nothing to hold them against.
        heard.hear(Spotify, None);
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Lrclib));
    }

    #[test]
    fn lines_out_of_step_lose_to_spotify_even_when_preferred() {
        let mut heard = answers(&[(Local, None), (Spotify, Some(Lines)), (Lrcred, None)]);
        let mut lrclib_first = wish(Mode::Auto);
        lrclib_first.order = vec![Lrclib, Spotify, Lrcred, Local];
        heard.hear(Lrclib, Some(Found::new(Lrclib, text(Lines, 0, 30))));
        assert_eq!(shown(&heard, &lrclib_first), Ok(Spotify));
        heard.hear(Lrclib, Some(Found::new(Lrclib, text(Lines, 0, 0))));
        assert_eq!(shown(&heard, &lrclib_first), Ok(Lrclib));
    }

    #[test]
    fn the_source_chosen_for_a_song_wins_as_it_is() {
        let mut heard = answers(&[(Local, None), (Spotify, Some(Lines)), (Lrcred, Some(Words))]);
        let late = text(Lines, 3_000, 0);
        heard.hear(Lrclib, Some(Found::new(Lrclib, late.clone())));
        let mut picked = wish(Mode::Auto);
        picked.pick = Some(Spotify);
        assert_eq!(shown(&heard, &picked), Ok(Spotify), "over karaoke");
        picked.pick = Some(Lrclib);
        assert_eq!(
            heard.next(&picked),
            Step::Settled(Answer::Found(Found::new(Lrclib, late))),
            "with its own times"
        );
        // It has no karaoke, so in that mode the others are asked as ever.
        picked.mode = Mode::Karaoke;
        assert_eq!(shown(&heard, &picked), Ok(Lrcred));
        // One that is turned off, or knows nothing, changes nothing.
        picked = wish(Mode::Auto);
        picked.pick = Some(Source::Netease);
        assert_eq!(shown(&heard, &picked), Ok(Lrcred));
        picked.pick = Some(Local);
        assert_eq!(shown(&heard, &picked), Ok(Lrcred));
        // Unheard, it is asked before anybody else.
        heard.forget(Lrclib);
        picked.pick = Some(Lrclib);
        assert!(matches!(heard.next(&picked), Step::Ask(Lrclib, Some(_))));
    }

    #[test]
    fn a_loaded_file_is_shown_in_auto_whatever_the_others_have() {
        let mut heard = answers(&[
            (Local, Some(Plain)),
            (Spotify, Some(Lines)),
            (Lrclib, Some(Words)),
            (Lrcred, None),
        ]);
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Lrclib));
        heard.own_file = true;
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Local));
        assert_eq!(shown(&heard, &wish(Mode::Karaoke)), Ok(Lrclib));
        let mut picked = wish(Mode::Auto);
        picked.pick = Some(Spotify);
        assert_eq!(shown(&heard, &picked), Ok(Spotify));
    }

    #[test]
    fn words_prove_an_instrumental_wrong() {
        for mode in Mode::ALL {
            let heard = answers(&[
                (Local, None),
                (Spotify, None),
                (Lrclib, Some(Instrumental)),
                (Lrcred, None),
            ]);
            assert_eq!(shown(&heard, &wish(mode)), Ok(Lrclib), "{mode:?}");
        }
        let heard = answers(&[
            (Local, None),
            (Spotify, Some(Lines)),
            (Lrclib, Some(Instrumental)),
            (Lrcred, None),
        ]);
        assert_eq!(shown(&heard, &wish(Mode::Auto)), Ok(Spotify));
        assert_eq!(
            shown(&heard, &wish(Mode::Karaoke)),
            Err(Answer::OtherTiming)
        );
    }

    #[test]
    fn the_list_of_sources_tells_what_each_has() {
        let heard = answers(&[(Spotify, Some(Lines)), (Lrclib, None)]);
        assert_eq!(heard.kind(Spotify), Some(Some(Lines)));
        assert_eq!(heard.kind(Lrclib), Some(None));
        assert_eq!(heard.kind(Lrcred), None);
        assert!(Mode::Auto.shows(Lines) && Mode::Synced.shows(Words));
        assert!(!Mode::Karaoke.shows(Lines) && !Mode::Synced.shows(Plain));
        assert!(!Mode::Auto.shows(Instrumental));
    }
}
