//! Lyrics files the listener loaded for a song: `.lrc`, `.txt` or
//! Lyricsfile YAML, copied into the app's own folder under the song's URI.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use sha1::{Digest, Sha1};

use crate::lyrics::Lyrics;

/// What the file dialog offers.
pub const EXTENSIONS: &[&str] = &["lrc", "txt", "yaml", "yml"];
const MAX_BYTES: u64 = 1 << 20;

/// Where the file for `uri` is kept. A local track's URI holds its tags, so
/// the name is a digest: any character, any length, on any file system.
pub fn path(dir: &Path, uri: &str) -> PathBuf {
    let name: String = Sha1::digest(uri.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    dir.join(format!("{name}.lyrics"))
}

/// The words in `text`, whichever of the formats it is in.
pub fn parse(text: &str) -> Option<Lyrics> {
    let text = text.trim_start_matches('\u{feff}');
    if let Ok(found) = super::lyricsfile::parse(text) {
        return found;
    }
    crate::lyrics::from_text(text)
}

/// The words loaded for `uri`, if any.
pub fn read(dir: &Path, uri: &str) -> Option<Lyrics> {
    parse(&std::fs::read_to_string(path(dir, uri)).ok()?)
}

pub fn exists(dir: &Path, uri: &str) -> bool {
    path(dir, uri).is_file()
}

/// Checks that `file` holds lyrics and keeps a copy for `uri`.
pub fn load(dir: &Path, uri: &str, file: &Path) -> Result<()> {
    let size = std::fs::metadata(file)
        .context("cannot read the file")?
        .len();
    if size > MAX_BYTES {
        bail!("the file is too large to be lyrics");
    }
    let bytes = std::fs::read(file).context("cannot read the file")?;
    let text = String::from_utf8(bytes)
        .ok()
        .context("the file is not UTF-8 text")?;
    if parse(&text).is_none() {
        bail!("the file has no lyrics");
    }
    std::fs::create_dir_all(dir).context("cannot create the lyrics folder")?;
    fastframe_file::write(&path(dir, uri), text.as_bytes()).context("cannot save the lyrics")?;
    Ok(())
}

/// Forgets the words loaded for `uri`. Nothing there is fine.
pub fn forget(dir: &Path, uri: &str) -> Result<()> {
    match std::fs::remove_file(path(dir, uri)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(error).context("cannot remove the lyrics")
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URI: &str = "spotify:local:Artist:Album:Song%3F:120";

    #[test]
    fn a_loaded_file_is_kept_until_it_is_forgotten() {
        let root =
            std::env::temp_dir().join(format!("spotifast-own-lyrics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("song.lrc");
        let dir = root.join("kept");
        std::fs::write(&file, "\u{feff}[00:01.00] A test line").unwrap();
        load(&dir, URI, &file).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert!(exists(&dir, URI));
        let lyrics = read(&dir, URI).unwrap();
        assert!(lyrics.synced);
        assert_eq!(lyrics.lines[0].text, "A test line");
        assert!(read(&dir, "spotify:track:other").is_none());
        forget(&dir, URI).unwrap();
        forget(&dir, URI).unwrap();
        assert!(!exists(&dir, URI));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn files_without_words_replace_nothing() {
        let root =
            std::env::temp_dir().join(format!("spotifast-bad-lyrics-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("empty.txt");
        std::fs::write(&file, "  \n").unwrap();
        assert!(load(&root, URI, &file).is_err());
        std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
        assert!(load(&root, URI, &file).is_err());
        assert!(!exists(&root, URI));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
