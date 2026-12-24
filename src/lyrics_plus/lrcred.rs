//! [lrc.red](https://lrc.red): word-timed, line-timed and plain lyrics,
//! filed by ISRC and read as Lyricsfile.

use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::lyrics::{Lyrics, Query, clean_artist, clean_title, loose_match, same_name};

const API: &str = "https://lrc.red";
const TIMEOUT: Duration = Duration::from_secs(8);
/// A result this far from the playing song's length is another recording.
const MAX_DRIFT_SECS: f64 = 5.0;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    hits: Vec<Hit>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Hit {
    isrc: String,
    title: String,
    artist: String,
    album: Option<String>,
    duration: Option<f64>,
}

pub async fn fetch(http: &reqwest::Client, query: &Query) -> Result<Option<Lyrics>> {
    fetch_from(http, API, query).await
}

async fn fetch_from(http: &reqwest::Client, api: &str, query: &Query) -> Result<Option<Lyrics>> {
    let words = format!("{} {}", clean_title(&query.title), query.artist);
    let mut search = reqwest::Url::parse(&format!("{api}/search.json"))?;
    search.query_pairs_mut().append_pair("q", words.trim());
    let Some(answer) = get(http, search).await? else {
        return Ok(None);
    };
    let answer: Answer = serde_json::from_str(&answer).context("unexpected answer from lrc.red")?;
    let Some(hit) = pick(&answer.hits, query) else {
        return Ok(None);
    };
    let mut file = reqwest::Url::parse(api)?;
    file.path_segments_mut()
        .map_err(|()| anyhow::anyhow!("not a web address"))?
        .push("s")
        .push(&format!("{}.lyricsfile.yaml", hit.isrc));
    match get(http, file).await? {
        Some(text) => super::lyricsfile::parse(&text),
        None => Ok(None),
    }
}

/// The page at `url`, or `None` when there is none.
async fn get(http: &reqwest::Client, url: reqwest::Url) -> Result<Option<String>> {
    let response = http
        .get(url)
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(reqwest::Error::without_url)
        .context("cannot reach lrc.red")?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        anyhow::bail!("lrc.red answered {}", response.status());
    }
    Ok(Some(
        response
            .text()
            .await
            .map_err(reqwest::Error::without_url)
            .context("unexpected answer from lrc.red")?,
    ))
}

/// The search result that is the playing recording: the same title by the
/// same artist, then the same album, then the closest length.
fn pick<'a>(hits: &'a [Hit], query: &Query) -> Option<&'a Hit> {
    let title = clean_title(&query.title);
    let artist = clean_artist(&query.artist);
    let length = f64::from(query.duration_ms) / 1000.0;
    let drift = |hit: &Hit| match hit.duration {
        Some(duration) if duration > 0.0 && length > 0.0 => (duration - length).abs(),
        _ => 0.0,
    };
    hits.iter()
        .filter(|hit| !hit.isrc.is_empty())
        .filter(|hit| same_name(&clean_title(&hit.title), &title))
        .filter(|hit| loose_match(&hit.artist, &artist))
        .filter(|hit| drift(hit) <= MAX_DRIFT_SECS)
        .min_by(|a, b| {
            let other_album = |hit: &Hit| {
                !hit.album
                    .as_deref()
                    .is_some_and(|album| same_name(album, &query.album))
            };
            other_album(a)
                .cmp(&other_album(b))
                .then(drift(a).total_cmp(&drift(b)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics_plus::netease::tests::{ok, serve};

    fn query() -> Query {
        Query {
            artist: "Artist".into(),
            title: "Song - Remastered 2011".into(),
            album: "Album".into(),
            duration_ms: 120_000,
        }
    }

    fn hit(isrc: &str, title: &str, artist: &str, album: &str, duration: f64) -> Hit {
        Hit {
            isrc: isrc.into(),
            title: title.into(),
            artist: artist.into(),
            album: Some(album.into()),
            duration: Some(duration),
        }
    }

    #[test]
    fn only_the_same_recording_is_taken() {
        let hits = [
            hit("A", "Song Two", "Artist", "Album", 120.0),
            hit("B", "Song", "Somebody", "Album", 120.0),
            hit("C", "Song", "Artist", "Album", 200.0),
            hit("D", "Song", "Artist", "Live", 120.0),
            hit("E", "Song", "Artist, Guest", "Album", 122.0),
        ];
        assert_eq!(pick(&hits, &query()).unwrap().isrc, "E");
        assert_eq!(pick(&hits[..4], &query()).unwrap().isrc, "D");
        assert!(pick(&hits[..3], &query()).is_none());
    }

    #[tokio::test]
    async fn a_found_song_is_read_by_its_isrc() {
        let search =
            r#"{"hits":[{"isrc":"XXABC0000001","title":"Song","artist":"Artist","duration":120}]}"#;
        let file = "version: \"1.0\"\nmetadata: {title: Song, artist: Artist}\nlines:\n- text: A test line\n  start_ms: 1000\n";
        let (api, server) = serve(vec![ok(search), ok(file)]).await;
        let http = crate::http::plain_builder().no_proxy().build().unwrap();
        let lyrics = fetch_from(&http, &api, &query()).await.unwrap().unwrap();
        assert!(lyrics.synced);
        assert_eq!(lyrics.lines[0].at_ms, Some(1000));
        let paths = server.await.unwrap();
        assert_eq!(paths[0], "/search.json?q=Song+Artist");
        assert_eq!(paths[1], "/s/XXABC0000001.lyricsfile.yaml");
    }

    #[tokio::test]
    async fn an_outage_is_an_error_and_a_missing_page_is_not() {
        let http = crate::http::plain_builder().no_proxy().build().unwrap();
        let down =
            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let (api, _) = serve(vec![down.to_owned()]).await;
        assert!(fetch_from(&http, &api, &query()).await.is_err());
        let missing = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let (api, _) = serve(vec![missing.to_owned()]).await;
        assert_eq!(fetch_from(&http, &api, &query()).await.unwrap(), None);
    }
}
