//! Netease Cloud Music: line- and word-timed lyrics, some with a Chinese
//! translation. The endpoints are its web player's and undocumented, so the
//! source is off until the listener turns it on.

use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{Found, Source};
use crate::lyrics::{
    Line, Lyrics, Query, Word, clean_artist, clean_title, leading_stamp, loose_match, parse_lrc,
    same_name,
};

const API: &str = "https://music.163.com/api";
const TIMEOUT: Duration = Duration::from_secs(8);
/// A result this far from the playing song's length is another recording.
const MAX_DRIFT_MS: u32 = 5_000;
/// What Netease files instead of words for music that has none.
const INSTRUMENTAL: &str = "纯音乐";

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Search {
    result: Option<Results>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Results {
    songs: Vec<Song>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Song {
    id: u64,
    name: String,
    artists: Vec<Named>,
    album: Named,
    /// Milliseconds.
    duration: u32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Named {
    name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    /// Whole lines, as LRC.
    lrc: Option<Text>,
    /// Timed words, in Netease's own notation.
    klyric: Option<Text>,
    /// The translation, as LRC with the same stamps.
    tlyric: Option<Text>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Text {
    lyric: Option<String>,
}

fn text(part: &Option<Text>) -> &str {
    part.as_ref()
        .and_then(|part| part.lyric.as_deref())
        .unwrap_or_default()
}

pub async fn fetch(http: &reqwest::Client, query: &Query) -> Result<Option<Found>> {
    fetch_from(http, API, query).await
}

async fn fetch_from(http: &reqwest::Client, api: &str, query: &Query) -> Result<Option<Found>> {
    let words = format!("{} {}", clean_title(&query.title), query.artist);
    let search: Search = get(
        http,
        &format!("{api}/search/get"),
        &[("s", words.trim()), ("type", "1"), ("limit", "10")],
    )
    .await?;
    let songs = search.result.unwrap_or_default().songs;
    let Some(song) = pick(&songs, query) else {
        return Ok(None);
    };
    let id = song.id.to_string();
    let answer: Answer = get(
        http,
        &format!("{api}/song/lyric"),
        &[
            ("id", id.as_str()),
            ("lv", "-1"),
            ("kv", "-1"),
            ("tv", "-1"),
        ],
    )
    .await?;
    Ok(read(&answer))
}

async fn get<T: DeserializeOwned>(
    http: &reqwest::Client,
    url: &str,
    params: &[(&str, &str)],
) -> Result<T> {
    let response = http
        .get(url)
        .query(params)
        // The web player's endpoints answer only requests from its pages.
        .header("Referer", "https://music.163.com/")
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(reqwest::Error::without_url)
        .context("cannot reach Netease")?;
    if !response.status().is_success() {
        anyhow::bail!("Netease answered {}", response.status());
    }
    // Sent as text/plain, so it is read by what it is, not by its label.
    let bytes = response
        .bytes()
        .await
        .map_err(reqwest::Error::without_url)
        .context("unexpected answer from Netease")?;
    serde_json::from_slice(&bytes).context("unexpected answer from Netease")
}

/// The search result that is the playing recording. The title has to match,
/// and so does the artist or, for one Netease files under another script,
/// the album.
fn pick<'a>(songs: &'a [Song], query: &Query) -> Option<&'a Song> {
    let title = clean_title(&query.title);
    let artist = clean_artist(&query.artist);
    let drift = |song: &Song| {
        if song.duration == 0 || query.duration_ms == 0 {
            0
        } else {
            song.duration.abs_diff(query.duration_ms)
        }
    };
    let album = |song: &Song| same_name(&song.album.name, &query.album);
    songs
        .iter()
        .filter(|song| loose_match(&clean_title(&song.name), &title))
        .filter(|song| {
            album(song)
                || song
                    .artists
                    .iter()
                    .any(|named| loose_match(&named.name, &artist))
        })
        .filter(|song| drift(song) <= MAX_DRIFT_MS)
        .min_by_key(|song| (!album(song), drift(song)))
}

fn read(answer: &Answer) -> Option<Found> {
    let whole = text(&answer.lrc);
    if whole.contains(INSTRUMENTAL) {
        return Some(Found::new(
            Source::Netease,
            Lyrics {
                instrumental: true,
                ..Lyrics::default()
            },
        ));
    }
    let mut lines = timed_words(text(&answer.klyric));
    if lines.is_empty() {
        lines = parse_lrc(whole);
    }
    lines.retain(|line| !is_credit(&line.text));
    // Blank stamps between lines are how Netease marks a pause; two in a row
    // or one at the head say nothing.
    lines.dedup_by(|next, line| next.text.is_empty() && line.text.is_empty());
    let synced = lines.iter().any(|line| !line.text.is_empty());
    if !synced {
        lines = whole
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && leading_stamp(line).is_none())
            .filter(|line| !line.starts_with('[') && !is_credit(line))
            .map(|line| Line {
                at_ms: None,
                text: line.to_owned(),
                words: Vec::new(),
            })
            .collect();
        if lines.is_empty() {
            return None;
        }
    }
    let translation = translation(&lines, text(&answer.tlyric));
    Some(Found {
        source: Source::Netease,
        lyrics: Lyrics {
            lines,
            synced,
            instrumental: false,
        },
        translation,
    })
}

/// The translation of each of `lines`, matched by its stamp.
fn translation(lines: &[Line], lrc: &str) -> Vec<String> {
    let mut translated = parse_lrc(lrc);
    translated.retain(|line| !line.text.is_empty() && !is_credit(&line.text));
    if translated.is_empty() {
        return Vec::new();
    }
    let found: Vec<String> = lines
        .iter()
        .map(|line| {
            translated
                .iter()
                .find(|other| line.at_ms.is_some() && other.at_ms == line.at_ms)
                // A line that was never translated comes back as itself.
                .filter(|other| other.text != line.text)
                .map(|other| other.text.clone())
                .unwrap_or_default()
        })
        .collect();
    if found.iter().all(String::is_empty) {
        Vec::new()
    } else {
        found
    }
}

/// `[start,length](0,length)word(0,length)word`: a line's start and length,
/// then each word after how long it is sung, all in milliseconds.
fn timed_words(text: &str) -> Vec<Line> {
    text.lines()
        .filter_map(|raw| {
            let (stamp, mut rest) = raw.trim().strip_prefix('[')?.split_once(']')?;
            let start: u32 = stamp.split_once(',')?.0.trim().parse().ok()?;
            let mut line = Line {
                at_ms: Some(start),
                ..Line::default()
            };
            let mut at_ms = start;
            let mut length = None;
            while !rest.is_empty() {
                if let Some((next, after)) = word_stamp(rest) {
                    at_ms = at_ms.saturating_add(length.unwrap_or(0));
                    length = Some(next);
                    rest = after;
                    let word = &rest[..next_stamp(rest)];
                    if !word.trim().is_empty() {
                        line.words.push(Word {
                            at_ms,
                            start: line.text.len(),
                        });
                    }
                    line.text.push_str(word);
                    rest = &rest[word.len()..];
                } else {
                    let word = &rest[..next_stamp(rest)];
                    line.text.push_str(word);
                    rest = &rest[word.len()..];
                }
            }
            line.text.truncate(line.text.trim_end().len());
            (!line.text.is_empty()).then_some(line)
        })
        .collect()
}

/// The `(offset,length)` at the head of `text`: the length, and what follows.
fn word_stamp(text: &str) -> Option<(u32, &str)> {
    let (stamp, rest) = text.strip_prefix('(')?.split_once(')')?;
    let (offset, length) = stamp.split_once(',')?;
    offset.trim().parse::<u32>().ok()?;
    Some((length.trim().parse().ok()?, rest))
}

/// Where the next word stamp starts, past the first character.
fn next_stamp(text: &str) -> usize {
    text.match_indices('(')
        .map(|(at, _)| at)
        .find(|at| *at > 0 && word_stamp(&text[*at..]).is_some())
        .unwrap_or(text.len())
}

/// Who wrote, arranged or recorded the song, which Netease times like words.
fn is_credit(text: &str) -> bool {
    const ROLES: &[&str] = &[
        "作词",
        "作曲",
        "词",
        "曲",
        "编曲",
        "制作",
        "制作人",
        "监制",
        "混音",
        "母带",
        "录音",
        "和声",
        "吉他",
        "贝斯",
        "鼓",
        "钢琴",
        "弦乐",
        "出品",
        "发行",
        "原唱",
        "翻唱",
        "lyrics by",
        "composed by",
        "produced by",
        "arranged by",
        "written by",
        "mixed by",
    ];
    let Some((role, _)) = text.split_once([':', '：']) else {
        return false;
    };
    let role = role.trim().to_lowercase();
    ROLES.iter().any(|known| {
        role == *known || (!known.is_ascii() && known.chars().count() > 1 && role.contains(known))
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A local server that gives each request, in turn, one of `answers`,
    /// and says what was asked for.
    pub(crate) async fn serve(
        answers: Vec<String>,
    ) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut paths = Vec::new();
            for answer in answers {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut bytes = [0u8; 4096];
                let len = socket.read(&mut bytes).await.unwrap();
                let request = String::from_utf8_lossy(&bytes[..len]).into_owned();
                paths.push(request.split_whitespace().nth(1).unwrap().to_owned());
                socket.write_all(answer.as_bytes()).await.unwrap();
            }
            paths
        });
        (format!("http://{address}"), server)
    }

    pub(crate) fn ok(body: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn answer(lrc: &str, klyric: &str, tlyric: &str) -> Answer {
        let part = |text: &str| {
            Some(Text {
                lyric: Some(text.to_owned()),
            })
        };
        Answer {
            lrc: part(lrc),
            klyric: part(klyric),
            tlyric: part(tlyric),
        }
    }

    #[test]
    fn timed_words_follow_each_other() {
        let found = read(&answer(
            "",
            "[1000,900](0,300)One (0,200)test(0,1) (0,400)line\nnot a line",
            "",
        ))
        .unwrap();
        let line = &found.lyrics.lines[0];
        assert_eq!(line.text, "One test line");
        let words: Vec<_> = line.words.iter().map(|w| (w.at_ms, w.start)).collect();
        assert_eq!(words, [(1000, 0), (1300, 4), (1501, 9)]);
    }

    #[test]
    fn brackets_in_the_words_are_words() {
        let lines = timed_words("[0,500](0,100)One (0,100)(two)");
        assert_eq!(lines[0].text, "One (two)");
        assert_eq!(lines[0].words.len(), 2);
    }

    #[test]
    fn credits_go_and_translations_find_their_line() {
        let found = read(&answer(
            "[00:00.00]作词 : Somebody\n[00:01.00]A test line\n[00:02.00]Note: a real line",
            "",
            "[00:01.00]测试\n[00:02.00]Note: a real line",
        ))
        .unwrap();
        assert!(found.lyrics.synced);
        let texts: Vec<_> = found.lyrics.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["A test line", "Note: a real line"]);
        assert_eq!(found.translation, ["测试", ""]);
    }

    #[test]
    fn plain_instrumental_and_empty_answers() {
        let plain = read(&answer("A test line\nAnother", "", "")).unwrap();
        assert!(!plain.lyrics.synced && plain.lyrics.lines.len() == 2);
        assert!(plain.translation.is_empty());
        let none = read(&answer("[00:00.00]纯音乐，请欣赏", "", "")).unwrap();
        assert!(none.lyrics.instrumental);
        assert_eq!(read(&Answer::default()), None);
        assert_eq!(read(&answer("[by:someone]", "", "")), None);
    }

    #[tokio::test]
    async fn the_playing_recording_is_looked_up() {
        let search = r#"{"result":{"songs":[
            {"id":1,"name":"Song","artists":[{"name":"Somebody"}],"album":{"name":"Other"},"duration":120000},
            {"id":2,"name":"Song","artists":[{"name":"Artist"}],"album":{"name":"Album"},"duration":300000},
            {"id":3,"name":"Song","artists":[{"name":"Artist"}],"album":{"name":"Album"},"duration":121000}]}}"#;
        let lyric =
            r#"{"lrc":{"lyric":"[00:01.00]A test line"},"klyric":{"lyric":null},"code":200}"#;
        let (api, server) = serve(vec![ok(search), ok(lyric)]).await;
        let http = crate::http::plain_builder().no_proxy().build().unwrap();
        let query = Query {
            artist: "Artist".into(),
            title: "Song".into(),
            album: "Album".into(),
            duration_ms: 120_000,
        };
        let found = fetch_from(&http, &api, &query).await.unwrap().unwrap();
        assert_eq!(found.lyrics.lines[0].text, "A test line");
        assert!(server.await.unwrap()[1].starts_with("/song/lyric?id=3&"));
    }
}
