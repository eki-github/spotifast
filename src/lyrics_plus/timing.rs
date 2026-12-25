//! What a text's timing is good for, and whether two sources time a song
//! alike.
//!
//! Spotify's line times follow the recording that is playing. Another
//! service may have timed another release, with a longer intro or a verse
//! cut, or have it plain wrong. The lines both of them know tell: when they
//! time the same recording, nearly all of these differ by the same amount,
//! and the other text only has to be moved by it.

use std::cmp::Reverse;

use crate::lyrics::{Line, Lyrics, normalize};

/// What a view can do with a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The source says that the song has no words.
    Instrumental,
    /// Words without times.
    Plain,
    /// Every line has its time.
    Lines,
    /// The words have theirs too: karaoke.
    Words,
}

impl Kind {
    pub fn of(lyrics: &Lyrics) -> Self {
        if lyrics.instrumental {
            Self::Instrumental
        } else if times_words(lyrics) {
            Self::Words
        } else if lyrics.synced {
            Self::Lines
        } else {
            Self::Plain
        }
    }
}

/// Whether `lyrics` time their words, line after line. A file may time the
/// words of a few lines only, or put one stamp before a whole line, which
/// says no more than the line's own time does. Neither is karaoke.
fn times_words(lyrics: &Lyrics) -> bool {
    let stamps = |line: &Line| {
        (0..line.words.len())
            .filter(|index| !line.word(*index).is_empty())
            .count()
    };
    let (mut worded, mut whole) = (0, 0);
    for line in &lyrics.lines {
        if stamps(line) > 1 {
            worded += 1;
        } else if line.text.split_whitespace().nth(1).is_some() {
            // A line of a single word is timed by its own stamp already.
            whole += 1;
        }
    }
    worded > 0 && worded >= whole
}

/// People mark the start of the same line by ear, this far apart at most.
const SAME_MOMENT_MS: i64 = 500;
/// How many in a hundred of the lines both sources have must agree. Texts of
/// the same recording agree in 70 to 100, others in fewer than 50.
const MOST: usize = 60;
/// Fewer lines than this prove nothing.
const ENOUGH: usize = 4;
/// A difference up to this is only how people mark a line.
const LEAVE_MS: i64 = 250;

/// `other` in step with `reference`: moved, when all of it is early or late
/// by the same amount. `None` when the two do not time the same recording,
/// or have too few lines in common to tell.
pub fn in_step(reference: &Lyrics, other: &Lyrics) -> Option<Lyrics> {
    let by_ms = difference(&starts(reference), &starts(other))?;
    Some(if by_ms.abs() <= LEAVE_MS {
        other.clone()
    } else {
        moved(other.clone(), by_ms)
    })
}

/// When each line that has words starts, and its words as they are compared.
fn starts(lyrics: &Lyrics) -> Vec<(i64, String)> {
    lyrics
        .lines
        .iter()
        .filter_map(|line| Some((i64::from(line.at_ms?), normalize(&line.text))))
        .filter(|(_, words)| !words.is_empty())
        .collect()
}

/// How much later `reference` has its lines than `other`, in milliseconds.
fn difference(reference: &[(i64, String)], other: &[(i64, String)]) -> Option<i64> {
    // Every way to match a line of the one with a line of the other. A
    // chorus matches itself each time it comes, but only the right match is
    // as far apart as the matches of all the other lines.
    let mut matches: Vec<(i64, usize)> = Vec::new();
    let mut shared = 0;
    for (index, (at, words)) in reference.iter().enumerate() {
        let before = matches.len();
        matches.extend(
            other
                .iter()
                .filter(|(_, theirs)| same_start(words, theirs))
                .map(|(theirs, _)| (at - theirs, index)),
        );
        shared += usize::from(matches.len() > before);
    }
    if shared < ENOUGH || shared * 3 < reference.len().min(other.len()) {
        return None;
    }
    // The amount most lines have in common: a window slides over all of them
    // in order, and `held` counts each line's matches inside it.
    matches.sort_unstable();
    let mut held = vec![0_usize; reference.len()];
    let (mut agreeing, mut first) = (0, 0);
    let mut best = ((0, Reverse(i64::MAX)), 0..0);
    for last in 0..matches.len() {
        let (amount, index) = matches[last];
        held[index] += 1;
        agreeing += usize::from(held[index] == 1);
        while amount - matches[first].0 > 2 * SAME_MOMENT_MS {
            let gone = matches[first].1;
            held[gone] -= 1;
            agreeing -= usize::from(held[gone] == 0);
            first += 1;
        }
        // Between equals, the least to move.
        let middle = matches[(first + last) / 2].0;
        let score = (agreeing, Reverse(middle.abs()));
        if score > best.0 {
            best = (score, first..last + 1);
        }
    }
    let ((agreeing, _), window) = best;
    (agreeing >= ENOUGH && agreeing * 100 >= shared * MOST)
        .then(|| matches[(window.start + window.end - 1) / 2].0)
}

/// Whether two lines start with the same words. One source may split a line
/// that the other keeps whole, and both start it at the same time.
fn same_start(one: &str, other: &str) -> bool {
    let (short, long) = if one.len() <= other.len() {
        (one, other)
    } else {
        (other, one)
    };
    long.strip_prefix(short).is_some_and(|rest| {
        // A single word opens too many lines to say which one this is.
        rest.is_empty() || (rest.starts_with(' ') && short.contains(' '))
    })
}

/// `lyrics` with every time `by_ms` later.
fn moved(mut lyrics: Lyrics, by_ms: i64) -> Lyrics {
    let later = |at_ms: u32| (i64::from(at_ms) + by_ms).clamp(0, i64::from(u32::MAX)) as u32;
    for line in &mut lyrics.lines {
        line.at_ms = line.at_ms.map(later);
        for word in &mut line.words {
            word.at_ms = later(word.at_ms);
        }
    }
    lyrics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::from_text;

    #[test]
    fn a_few_stamps_do_not_make_karaoke() {
        let kind = |text: &str| Kind::of(&from_text(text).unwrap());
        assert_eq!(
            kind("[00:01]<00:01>One <00:02>line\n[00:03]<00:03>Hey"),
            Kind::Words
        );
        assert_eq!(kind("[00:01]One line\n[00:03]Another line"), Kind::Lines);
        assert_eq!(kind("One line\nAnother line"), Kind::Plain);
        // One stamp before the whole line, with or without one that ends it.
        assert_eq!(
            kind("[00:01]<00:01>One line\n[00:03]<00:03>Another line"),
            Kind::Lines
        );
        assert_eq!(kind("[00:01]<00:01>One line<00:02>"), Kind::Lines);
        // One line in three, and two in three.
        let (worded, whole) = ("[00:01]<00:01>One <00:02>line\n", "[00:03]Another line\n");
        assert_eq!(kind(&format!("{worded}{whole}{whole}")), Kind::Lines);
        assert_eq!(kind(&format!("{worded}{worded}{whole}")), Kind::Words);
        let instrumental = Lyrics {
            instrumental: true,
            ..Lyrics::default()
        };
        assert_eq!(Kind::of(&instrumental), Kind::Instrumental);
    }

    /// A made-up song with a part that comes three times.
    const SONG: &[(i64, &str)] = &[
        (10_000, "The first line of it"),
        (14_000, "and then a second one"),
        (18_500, "This part comes again"),
        (22_000, "with a different tail"),
        (30_000, "Now the middle begins"),
        (35_000, "going on a little longer"),
        (40_500, "This part comes again"),
        (45_000, "Nobody saw this coming"),
        (52_000, "This part comes again"),
        (58_000, "and that is the end"),
    ];

    /// `SONG` with each line's time as `at` makes it from its place and time.
    fn song(at: impl Fn(usize, i64) -> i64) -> Lyrics {
        Lyrics {
            lines: SONG
                .iter()
                .enumerate()
                .map(|(index, (start, text))| Line {
                    at_ms: Some(at(index, *start) as u32),
                    text: (*text).to_owned(),
                    words: Vec::new(),
                })
                .collect(),
            synced: true,
            instrumental: false,
        }
    }

    fn first_line(lyrics: &Lyrics) -> u32 {
        lyrics.lines[0].at_ms.unwrap()
    }

    #[test]
    fn a_text_in_step_stays_as_it_is() {
        let spotify = song(|_, at| at);
        // Marked by somebody else, a little early here and late there.
        let other = song(|index, at| at + [120, -90, 200, -160][index % 4]);
        assert_eq!(in_step(&spotify, &other), Some(other));
    }

    #[test]
    fn a_text_that_is_late_as_a_whole_is_moved_words_and_all() {
        let spotify = song(|_, at| at);
        for late in [-9_000, -700, 700, 4_200, 21_000] {
            let mut other = song(|index, at| at + late + [80, -60][index % 2]);
            other.lines[0].words = vec![crate::lyrics::Word {
                at_ms: (10_500 + late) as u32,
                start: 0,
            }];
            let moved = in_step(&spotify, &other).expect("the same recording");
            assert!(
                first_line(&moved).abs_diff(10_000) <= 150,
                "{late}: {}",
                first_line(&moved)
            );
            assert!(moved.lines[0].words[0].at_ms.abs_diff(10_500) <= 150);
        }
    }

    #[test]
    fn a_text_that_runs_its_own_way_is_refused() {
        let spotify = song(|_, at| at);
        // Slower all along, as another cut of the song would be.
        assert_eq!(in_step(&spotify, &song(|_, at| at * 13 / 10)), None);
        // In step at first, then after a verse Spotify's does not have.
        let split = song(|index, at| if index < 5 { at } else { at + 15_000 });
        assert_eq!(in_step(&spotify, &split), None);
        // The words of something else.
        let mut stranger = song(|_, at| at);
        for line in &mut stranger.lines {
            line.text = format!("Something else {}", line.text);
        }
        assert_eq!(in_step(&spotify, &stranger), None);
    }

    #[test]
    fn lines_split_in_two_and_other_spelling_still_match() {
        let spotify = song(|_, at| at);
        let mut other = song(|_, at| at + 1_000);
        // "Now the middle" | "begins", as another source may have it.
        other.lines[4].text = "Now the middle".into();
        other.lines.insert(
            5,
            Line {
                at_ms: Some(33_000),
                text: "begins".into(),
                words: Vec::new(),
            },
        );
        for line in &mut other.lines {
            line.text = line.text.to_uppercase() + "!";
        }
        let moved = in_step(&spotify, &other).expect("the same recording");
        assert_eq!(first_line(&moved), 10_000);
    }

    #[test]
    fn too_little_in_common_says_nothing() {
        let spotify = song(|_, at| at);
        let mut short = song(|_, at| at);
        short.lines.truncate(3);
        assert_eq!(in_step(&spotify, &short), None);
        assert_eq!(in_step(&short, &spotify), None);
        let plain = from_text("The first line of it\nand then a second one").unwrap();
        assert_eq!(in_step(&spotify, &plain), None);
        assert_eq!(in_step(&Lyrics::default(), &spotify), None);
    }

    /// The same few words over and over match each other everywhere, and the
    /// least movement is the right one.
    #[test]
    fn a_song_of_one_repeated_line_stays_put() {
        let same = |late: u32| Lyrics {
            lines: (0..60)
                .map(|index| Line {
                    at_ms: Some(5_000 + index * 2_000 + late),
                    text: "The same line again".into(),
                    words: Vec::new(),
                })
                .collect(),
            synced: true,
            instrumental: false,
        };
        assert_eq!(in_step(&same(0), &same(0)), Some(same(0)));
        assert_eq!(in_step(&same(0), &same(100)), Some(same(100)));
    }
}
