//! Lyricsfile, the YAML format LRCLIB and lrc.red publish word timing in.
//!
//! A file holds a title and an artist, then `lines` with a start in
//! milliseconds and, in a line that has them, `words` timed the same way.
//! `plain` is the text for a song nobody timed.

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::lyrics::{Line, Lyrics, Word};

/// Larger than any song's words, and small enough to parse at once.
const MAX_BYTES: usize = 1 << 20;
const MAX_WORDS: usize = 50_000;

#[derive(Debug, Deserialize)]
struct File {
    version: String,
    metadata: Metadata,
    #[serde(default)]
    lines: Vec<Timed>,
    #[serde(default)]
    plain: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Metadata {
    #[serde(default)]
    instrumental: bool,
}

#[derive(Debug, Deserialize)]
struct Timed {
    text: String,
    start_ms: u32,
    #[serde(default)]
    words: Vec<TimedWord>,
}

#[derive(Debug, Deserialize)]
struct TimedWord {
    text: String,
    start_ms: u32,
}

/// Reads a Lyricsfile. `Ok(None)` is a valid file without words.
pub fn parse(text: &str) -> Result<Option<Lyrics>> {
    if text.len() > MAX_BYTES {
        bail!("the Lyricsfile is too large");
    }
    let file: File = serde_norway::from_str(text).context("not a Lyricsfile")?;
    if file.version != "1.0" {
        bail!("Lyricsfile version {} is not supported", file.version);
    }
    if file
        .lines
        .iter()
        .map(|line| line.words.len())
        .sum::<usize>()
        > MAX_WORDS
    {
        bail!("the Lyricsfile has too many words");
    }
    if file.metadata.instrumental {
        return Ok(Some(Lyrics {
            instrumental: true,
            ..Lyrics::default()
        }));
    }
    if !file.lines.is_empty() {
        let mut lines: Vec<Line> = file.lines.into_iter().map(line).collect();
        lines.sort_by_key(|line| line.at_ms);
        if lines.iter().any(|line| !line.text.is_empty()) {
            return Ok(Some(Lyrics {
                lines,
                synced: true,
                instrumental: false,
            }));
        }
    }
    Ok(file.plain.as_deref().and_then(plain))
}

fn plain(text: &str) -> Option<Lyrics> {
    let text = text.trim();
    (!text.is_empty()).then(|| Lyrics {
        lines: text
            .lines()
            .map(|line| Line {
                at_ms: None,
                text: line.trim_end().to_owned(),
                words: Vec::new(),
            })
            .collect(),
        synced: false,
        instrumental: false,
    })
}

fn line(timed: Timed) -> Line {
    let text = timed.text.trim().to_owned();
    let words = words(&timed, &text).unwrap_or_default();
    Line {
        at_ms: Some(timed.start_ms),
        text,
        words,
    }
}

/// Where each word starts in `text`. `None` when the words do not spell the
/// line: its timing cannot be placed, so the line lights up as a whole.
fn words(timed: &Timed, text: &str) -> Option<Vec<Word>> {
    if text.is_empty() {
        return None;
    }
    let mut sorted: Vec<&TimedWord> = timed.words.iter().collect();
    sorted.sort_by_key(|word| word.start_ms);
    let mut words = Vec::with_capacity(sorted.len());
    let mut at = 0;
    for word in sorted {
        let sung = word.text.trim();
        if sung.is_empty() {
            continue;
        }
        // Files differ in which word carries the space between two, so only
        // spaces may lie between where one ends and the next is found.
        let gap = text[at..].len() - text[at..].trim_start().len();
        let start = at + gap;
        if !text[start..].starts_with(sung) {
            return None;
        }
        words.push(Word {
            at_ms: word.start_ms,
            start: if words.is_empty() { 0 } else { start },
        });
        at = start + sung.len();
    }
    text[at..].trim().is_empty().then_some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "version: \"1.0\"\nmetadata:\n  title: Song\n  artist: Artist\n";

    fn parsed(body: &str) -> Lyrics {
        parse(&format!("{HEAD}{body}")).unwrap().unwrap()
    }

    #[test]
    fn words_are_placed_in_their_line() {
        let lyrics = parsed(
            "lines:\n\
             - text: Second line here\n  start_ms: 5000\n\
             - text: One test line\n  start_ms: 1000\n  end_ms: 3000\n  words:\n\
             \x20 - {text: 'One ', start_ms: 1000, end_ms: 1300}\n\
             \x20 - {text: 'test ', start_ms: 1300}\n\
             \x20 - {text: line, start_ms: 1900}\n",
        );
        assert!(lyrics.synced);
        let first = &lyrics.lines[0];
        assert_eq!(first.text, "One test line");
        let starts: Vec<_> = first.words.iter().map(|w| (w.at_ms, w.start)).collect();
        assert_eq!(starts, [(1000, 0), (1300, 4), (1900, 9)]);
        assert!(lyrics.lines[1].words.is_empty(), "lines come in time order");
    }

    #[test]
    fn words_that_do_not_spell_their_line_leave_it_whole() {
        let lyrics = parsed(
            "lines:\n- text: One test line\n  start_ms: 0\n  words:\n  - {text: Other, start_ms: 0}\n",
        );
        assert!(lyrics.synced && lyrics.lines[0].words.is_empty());
    }

    #[test]
    fn syllables_and_other_scripts_are_placed_by_bytes() {
        let lyrics = parsed(
            "lines:\n- text: żółty kot\n  start_ms: 0\n  words:\n\
             \x20 - {text: żół, start_ms: 0}\n  - {text: ty, start_ms: 200}\n\
             \x20 - {text: ' kot', start_ms: 400}\n",
        );
        let line = &lyrics.lines[0];
        let pieces: Vec<&str> = (0..line.words.len())
            .map(|i| &line.text[line.words[i].start..line.word_end(i)])
            .collect();
        assert_eq!(pieces, ["żół", "ty ", "kot"]);
    }

    #[test]
    fn plain_and_instrumental_files_are_read() {
        let lyrics = parsed("plain: |\n  A test line\n\n  Another\n");
        assert!(!lyrics.synced);
        assert_eq!(lyrics.lines.len(), 3);
        let instrumental =
            "version: \"1.0\"\nmetadata: {title: Song, artist: Artist, instrumental: true}\n";
        assert!(parse(instrumental).unwrap().unwrap().instrumental);
        assert_eq!(parse(HEAD).unwrap(), None);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(parse("just text").is_err());
        assert!(parse("version: \"2.0\"\nmetadata: {}\n").is_err());
        assert!(parse(&" ".repeat(MAX_BYTES + 1)).is_err());
        assert!(parse(&format!("{HEAD}lines:\n- text: A\n  start_ms: -5\n")).is_err());
    }
}
