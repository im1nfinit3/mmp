//! Pure data types for the music library.

use std::path::{Path, PathBuf};

pub const UNKNOWN_ARTIST: &str = "Unknown Artist";
pub const UNKNOWN_ALBUM: &str = "Unknown Album";

/// A single song/track in the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
    /// Database row id (0 if not yet persisted).
    pub db_id: i64,
}

impl Song {
    pub fn new(path: PathBuf) -> Self {
        let filename = fallback_title_for_path(&path);
        Self {
            path,
            title: filename,
            artist: String::from(UNKNOWN_ARTIST),
            album: String::from(UNKNOWN_ALBUM),
            duration_secs: 0,
            db_id: 0,
        }
    }

    /// Same completeness check as the old `Song::has_complete_metadata`,
    /// but without requiring a fully-constructed [`Song`]. Useful when
    /// validating database rows.
    pub fn metadata_is_complete(
        path: &Path,
        title: &str,
        artist: &str,
        album: &str,
        duration_secs: u64,
    ) -> bool {
        let fallback_title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Unknown");

        title != fallback_title
            && artist != UNKNOWN_ARTIST
            && album != UNKNOWN_ALBUM
            && duration_secs > 0
    }
}

pub fn fallback_title_for_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}
