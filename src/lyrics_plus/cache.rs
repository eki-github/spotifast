//! Answers of the sources that Spotifast's own lyrics cache does not cover,
//! kept beside it, translation included.

use std::future::Future;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::{Found, Source};
use crate::lyrics::{CACHE_LIFETIME, NONE_LIFETIME, Query, cache_key, older_than};

/// The shape of a cached answer, and how it was looked for. One of another
/// version is asked for again.
const VERSION: u32 = 2;

#[derive(Serialize, Deserialize)]
struct Cached {
    version: u32,
    found: Option<Found>,
}

fn path(dir: &Path, source: Source, query: &Query) -> PathBuf {
    dir.join(format!("plus-{}-{}.json", source.id(), cache_key(query)))
}

fn read(path: &Path) -> Option<Option<Found>> {
    let cached: Cached = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    (cached.version == VERSION).then_some(cached.found)
}

/// The cached answer while it is fresh, or what `ask` finds. An outage gives
/// an older transcription if there is one, and is never kept as "none".
pub async fn through(
    dir: &Path,
    source: Source,
    query: &Query,
    ask: impl Future<Output = Result<Option<Found>>>,
) -> Result<Option<Found>> {
    let path = path(dir, source, query);
    let held = read(&path);
    if let Some(answer) = &held {
        let lifetime = if answer.is_some() {
            CACHE_LIFETIME
        } else {
            NONE_LIFETIME
        };
        if !older_than(&path, lifetime) {
            return Ok(answer.clone());
        }
    }
    let found = match ask.await {
        Ok(found) => found,
        Err(error) => return held.flatten().map(Some).ok_or(error),
    };
    let cached = Cached {
        version: VERSION,
        found,
    };
    if let Ok(text) = serde_json::to_string(&cached) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, text);
    }
    Ok(cached.found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn answers_are_kept_and_outages_are_not() {
        let dir = std::env::temp_dir().join(format!("spotifast-plus-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let query = Query {
            artist: "Artist".into(),
            title: "Song".into(),
            album: String::new(),
            duration_ms: 0,
        };
        let down = async { anyhow::bail!("down") };
        assert!(through(&dir, Source::Netease, &query, down).await.is_err());
        let found = Found {
            source: Source::Netease,
            lyrics: crate::lyrics::from_text("[00:01.00] A test line").unwrap(),
            translation: vec!["测试".into()],
        };
        let answer = found.clone();
        let kept = through(&dir, Source::Netease, &query, async { Ok(Some(answer)) }).await;
        assert_eq!(kept.unwrap(), Some(found.clone()));
        let down = async { anyhow::bail!("down") };
        let again = through(&dir, Source::Netease, &query, down).await;
        assert_eq!(again.unwrap(), Some(found));
        let other = through(&dir, Source::Lrcred, &query, async { Ok(None) }).await;
        assert_eq!(other.unwrap(), None, "each source has its own answers");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
