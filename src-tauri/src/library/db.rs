//! SQLite storage for the local library, with FTS5 full-text search.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};

use super::model::{Album, Artist, LibraryStats, SearchResults, Track, TrackMeta};

pub type DbResult<T> = rusqlite::Result<T>;

/// Schema migrations; index + 1 == `PRAGMA user_version` after applying.
const MIGRATIONS: &[&str] = &[
    // v1: tracks, albums, full-text index
    r#"
    CREATE TABLE albums (
        id      INTEGER PRIMARY KEY,
        title   TEXT NOT NULL,
        artist  TEXT NOT NULL,
        UNIQUE (title, artist)
    );
    CREATE TABLE tracks (
        id            INTEGER PRIMARY KEY,
        path          TEXT NOT NULL UNIQUE,
        title         TEXT NOT NULL,
        artist        TEXT NOT NULL,
        album_artist  TEXT NOT NULL,
        album         TEXT NOT NULL,
        album_id      INTEGER NOT NULL REFERENCES albums(id),
        genre         TEXT,
        year          INTEGER,
        track_no      INTEGER,
        disc_no       INTEGER,
        duration_ms   INTEGER NOT NULL,
        sample_rate   INTEGER,
        bit_depth     INTEGER,
        channels      INTEGER,
        codec         TEXT NOT NULL,
        rg_track_gain REAL, rg_track_peak REAL, rg_album_gain REAL, rg_album_peak REAL,
        artwork       TEXT,
        mtime         INTEGER NOT NULL,
        size          INTEGER NOT NULL,
        added_at      INTEGER NOT NULL DEFAULT (unixepoch())
    );
    CREATE INDEX tracks_album ON tracks(album_id, disc_no, track_no);
    CREATE INDEX tracks_artist ON tracks(album_artist);

    CREATE VIRTUAL TABLE tracks_fts USING fts5(
        title, artist, album, album_artist, genre,
        content='tracks', content_rowid='id',
        tokenize='unicode61 remove_diacritics 2'
    );
    CREATE TRIGGER tracks_ai AFTER INSERT ON tracks BEGIN
        INSERT INTO tracks_fts(rowid, title, artist, album, album_artist, genre)
        VALUES (new.id, new.title, new.artist, new.album, new.album_artist, new.genre);
    END;
    CREATE TRIGGER tracks_ad AFTER DELETE ON tracks BEGIN
        INSERT INTO tracks_fts(tracks_fts, rowid, title, artist, album, album_artist, genre)
        VALUES ('delete', old.id, old.title, old.artist, old.album, old.album_artist, old.genre);
    END;
    CREATE TRIGGER tracks_au AFTER UPDATE ON tracks BEGIN
        INSERT INTO tracks_fts(tracks_fts, rowid, title, artist, album, album_artist, genre)
        VALUES ('delete', old.id, old.title, old.artist, old.album, old.album_artist, old.genre);
        INSERT INTO tracks_fts(rowid, title, artist, album, album_artist, genre)
        VALUES (new.id, new.title, new.artist, new.album, new.album_artist, new.genre);
    END;
    "#,
    // v2: playlists (local section only)
    r#"
    CREATE TABLE playlists (
        id         INTEGER PRIMARY KEY,
        name       TEXT NOT NULL,
        created_at INTEGER NOT NULL DEFAULT (unixepoch()),
        updated_at INTEGER NOT NULL DEFAULT (unixepoch())
    );
    CREATE TABLE playlist_items (
        playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
        position    INTEGER NOT NULL,
        track_id    INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
        PRIMARY KEY (playlist_id, position)
    );
    "#,
];

const TRACK_COLS: &str = "t.id, t.path, t.title, t.artist, t.album_artist, t.album, t.genre, t.year, \
    t.track_no, t.disc_no, t.duration_ms, t.sample_rate, t.bit_depth, t.channels, t.codec, \
    t.rg_track_gain, t.rg_track_peak, t.rg_album_gain, t.rg_album_peak, t.artwork, t.mtime, t.size";

const ALBUM_SELECT: &str = "SELECT a.id, a.title, a.artist, MAX(t.year), COUNT(t.id), \
    SUM(t.duration_ms), MAX(t.artwork), MIN(t.codec), MAX(t.bit_depth), MAX(t.sample_rate) \
    FROM albums a JOIN tracks t ON t.album_id = a.id";

pub struct Db {
    pub(crate) conn: Connection,
}

impl Db {
    pub fn open(path: &Path) -> DbResult<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> DbResult<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> DbResult<Self> {
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as i64)?;
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    /// path → (mtime, size) for every known file, used for incremental scans.
    pub fn known_files(&self) -> DbResult<HashMap<String, (i64, u64)>> {
        let mut stmt = self.conn.prepare("SELECT path, mtime, size FROM tracks")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get::<_, i64>(2)? as u64))))?;
        rows.collect()
    }

    /// Insert or update tracks (by path) in one transaction.
    pub fn upsert_tracks(&mut self, metas: &[TrackMeta]) -> DbResult<()> {
        let tx = self.conn.transaction()?;
        {
            let mut album_get = tx.prepare_cached("SELECT id FROM albums WHERE title = ?1 AND artist = ?2")?;
            let mut album_ins = tx.prepare_cached("INSERT INTO albums (title, artist) VALUES (?1, ?2)")?;
            let mut track_up = tx.prepare_cached(
                "INSERT INTO tracks (path, title, artist, album_artist, album, album_id, genre, year,
                    track_no, disc_no, duration_ms, sample_rate, bit_depth, channels, codec,
                    rg_track_gain, rg_track_peak, rg_album_gain, rg_album_peak, artwork, mtime, size)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22)
                 ON CONFLICT(path) DO UPDATE SET
                    title=excluded.title, artist=excluded.artist, album_artist=excluded.album_artist,
                    album=excluded.album, album_id=excluded.album_id, genre=excluded.genre,
                    year=excluded.year, track_no=excluded.track_no, disc_no=excluded.disc_no,
                    duration_ms=excluded.duration_ms, sample_rate=excluded.sample_rate,
                    bit_depth=excluded.bit_depth, channels=excluded.channels, codec=excluded.codec,
                    rg_track_gain=excluded.rg_track_gain, rg_track_peak=excluded.rg_track_peak,
                    rg_album_gain=excluded.rg_album_gain, rg_album_peak=excluded.rg_album_peak,
                    artwork=excluded.artwork, mtime=excluded.mtime, size=excluded.size",
            )?;
            for m in metas {
                let album_id: i64 =
                    match album_get.query_row(params![m.album, m.album_artist], |r| r.get(0)).optional()? {
                        Some(id) => id,
                        None => {
                            album_ins.execute(params![m.album, m.album_artist])?;
                            tx.last_insert_rowid()
                        }
                    };
                track_up.execute(params![
                    m.path,
                    m.title,
                    m.artist,
                    m.album_artist,
                    m.album,
                    album_id,
                    m.genre,
                    m.year,
                    m.track_no,
                    m.disc_no,
                    m.duration_ms as i64,
                    m.sample_rate,
                    m.bit_depth,
                    m.channels,
                    m.codec,
                    m.rg_track_gain,
                    m.rg_track_peak,
                    m.rg_album_gain,
                    m.rg_album_peak,
                    m.artwork,
                    m.mtime,
                    m.size as i64
                ])?;
            }
        }
        tx.execute("DELETE FROM albums WHERE id NOT IN (SELECT DISTINCT album_id FROM tracks)", [])?;
        tx.commit()
    }

    pub fn remove_paths(&mut self, paths: &[String]) -> DbResult<usize> {
        let tx = self.conn.transaction()?;
        let mut n = 0;
        {
            let mut del = tx.prepare_cached("DELETE FROM tracks WHERE path = ?1")?;
            for p in paths {
                n += del.execute([p])?;
            }
        }
        tx.execute("DELETE FROM albums WHERE id NOT IN (SELECT DISTINCT album_id FROM tracks)", [])?;
        tx.commit()?;
        Ok(n)
    }

    pub fn stats(&self) -> DbResult<LibraryStats> {
        self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM tracks), (SELECT COUNT(*) FROM albums),
                    (SELECT COUNT(DISTINCT album_artist) FROM tracks),
                    (SELECT COALESCE(SUM(duration_ms), 0) FROM tracks)",
            [],
            |r| {
                Ok(LibraryStats {
                    tracks: r.get(0)?,
                    albums: r.get(1)?,
                    artists: r.get(2)?,
                    total_duration_ms: r.get::<_, i64>(3)? as u64,
                })
            },
        )
    }

    pub fn track(&self, id: i64) -> DbResult<Option<Track>> {
        self.conn
            .query_row(&format!("SELECT {TRACK_COLS} FROM tracks t WHERE t.id = ?1"), [id], row_to_track)
            .optional()
    }

    /// Tracks by id, returned in the order of `ids` (missing ids are skipped).
    pub fn tracks_by_ids(&self, ids: &[i64]) -> DbResult<Vec<Track>> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let placeholders = vec!["?"; ids.len()].join(",");
        let mut stmt =
            self.conn.prepare(&format!("SELECT {TRACK_COLS} FROM tracks t WHERE t.id IN ({placeholders})"))?;
        let mut found: HashMap<i64, Track> = stmt
            .query_map(params_from_iter(ids), row_to_track)?
            .map(|r| r.map(|t| (t.id, t)))
            .collect::<DbResult<_>>()?;
        Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
    }

    /// All track ids in library order (same order as `tracks`).
    pub fn track_ids(&self) -> DbResult<Vec<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM tracks ORDER BY album_artist COLLATE NOCASE, album COLLATE NOCASE, disc_no, track_no, title",
        )?;
        stmt.query_map([], |r| r.get(0))?.collect()
    }

    pub fn tracks(&self, limit: u32, offset: u32) -> DbResult<Vec<Track>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TRACK_COLS} FROM tracks t
             ORDER BY t.album_artist COLLATE NOCASE, t.album COLLATE NOCASE, t.disc_no, t.track_no, t.title
             LIMIT ?1 OFFSET ?2"
        ))?;
        stmt.query_map([limit, offset], row_to_track)?.collect()
    }

    pub fn album_tracks(&self, album_id: i64) -> DbResult<Vec<Track>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TRACK_COLS} FROM tracks t WHERE t.album_id = ?1
             ORDER BY COALESCE(t.disc_no, 1), COALESCE(t.track_no, 9999), t.title"
        ))?;
        stmt.query_map([album_id], row_to_track)?.collect()
    }

    pub fn albums(&self) -> DbResult<Vec<Album>> {
        let mut stmt = self.conn.prepare(&format!(
            "{ALBUM_SELECT} GROUP BY a.id ORDER BY a.artist COLLATE NOCASE, MAX(t.year), a.title COLLATE NOCASE"
        ))?;
        stmt.query_map([], row_to_album)?.collect()
    }

    pub fn recently_added(&self, limit: u32) -> DbResult<Vec<Album>> {
        let mut stmt = self
            .conn
            .prepare(&format!("{ALBUM_SELECT} GROUP BY a.id ORDER BY MAX(t.added_at) DESC, a.id DESC LIMIT ?1"))?;
        stmt.query_map([limit], row_to_album)?.collect()
    }

    pub fn artist_albums(&self, artist: &str) -> DbResult<Vec<Album>> {
        let mut stmt = self.conn.prepare(&format!(
            "{ALBUM_SELECT} WHERE a.artist = ?1 GROUP BY a.id ORDER BY MAX(t.year), a.title COLLATE NOCASE"
        ))?;
        stmt.query_map([artist], row_to_album)?.collect()
    }

    pub fn artists(&self) -> DbResult<Vec<Artist>> {
        let mut stmt = self.conn.prepare(
            "SELECT album_artist, COUNT(DISTINCT album_id), COUNT(*) FROM tracks
             GROUP BY album_artist ORDER BY album_artist COLLATE NOCASE",
        )?;
        stmt.query_map([], row_to_artist)?.collect()
    }

    /// Prefix search across title/artist/album/genre. "beat abb" matches "Abbey Road" by The Beatles.
    pub fn search(&self, query: &str, limit: u32) -> DbResult<SearchResults> {
        let Some(fts) = fts_query(query) else {
            return Ok(SearchResults::default());
        };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TRACK_COLS} FROM tracks_fts f JOIN tracks t ON t.id = f.rowid
             WHERE tracks_fts MATCH ?1 ORDER BY bm25(tracks_fts, 10.0, 5.0, 4.0, 3.0, 1.0) LIMIT ?2"
        ))?;
        let tracks: Vec<Track> = stmt.query_map(params![fts, limit], row_to_track)?.collect::<DbResult<_>>()?;

        let mut stmt = self.conn.prepare(&format!(
            "{ALBUM_SELECT} WHERE a.id IN (SELECT t2.album_id FROM tracks_fts f JOIN tracks t2 ON t2.id = f.rowid
                 WHERE tracks_fts MATCH ?1)
             GROUP BY a.id ORDER BY a.artist COLLATE NOCASE, a.title COLLATE NOCASE LIMIT ?2"
        ))?;
        let albums = stmt.query_map(params![fts, limit], row_to_album)?.collect::<DbResult<_>>()?;

        // Artists of matching tracks whose name contains at least one of the words.
        let artist_any =
            fts_terms(query).map(|t| format!("{{album_artist artist}} : ({})", t.join(" OR "))).unwrap_or_default();
        let mut stmt = self.conn.prepare(
            "SELECT t.album_artist, COUNT(DISTINCT t.album_id), COUNT(*) FROM tracks_fts f
             JOIN tracks t ON t.id = f.rowid WHERE tracks_fts MATCH ?1
               AND t.id IN (SELECT rowid FROM tracks_fts WHERE tracks_fts MATCH ?3)
             GROUP BY t.album_artist ORDER BY COUNT(*) DESC LIMIT ?2",
        )?;
        let artists = stmt.query_map(params![fts, limit, artist_any], row_to_artist)?.collect::<DbResult<_>>()?;

        Ok(SearchResults { tracks, albums, artists })
    }
}

/// Turn user input into a safe FTS5 query: every word becomes a quoted prefix term.
pub fn fts_query(input: &str) -> Option<String> {
    fts_terms(input).map(|t| t.join(" "))
}

/// Each word as a quoted prefix term; quotes are stripped so input can't inject FTS syntax.
fn fts_terms(input: &str) -> Option<Vec<String>> {
    let terms: Vec<String> = input
        .split_whitespace()
        .map(|w| w.replace('"', ""))
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    (!terms.is_empty()).then_some(terms)
}

fn row_to_track(r: &Row) -> DbResult<Track> {
    Ok(Track {
        id: r.get(0)?,
        meta: TrackMeta {
            path: r.get(1)?,
            title: r.get(2)?,
            artist: r.get(3)?,
            album_artist: r.get(4)?,
            album: r.get(5)?,
            genre: r.get(6)?,
            year: r.get(7)?,
            track_no: r.get(8)?,
            disc_no: r.get(9)?,
            duration_ms: r.get::<_, i64>(10)? as u64,
            sample_rate: r.get(11)?,
            bit_depth: r.get(12)?,
            channels: r.get(13)?,
            codec: r.get(14)?,
            rg_track_gain: r.get(15)?,
            rg_track_peak: r.get(16)?,
            rg_album_gain: r.get(17)?,
            rg_album_peak: r.get(18)?,
            artwork: r.get(19)?,
            mtime: r.get(20)?,
            size: r.get::<_, i64>(21)? as u64,
        },
    })
}

fn row_to_album(r: &Row) -> DbResult<Album> {
    let codec: String = r.get(7)?;
    let bit_depth: Option<u8> = r.get(8)?;
    let sample_rate: Option<u32> = r.get(9)?;
    Ok(Album {
        id: r.get(0)?,
        title: r.get(1)?,
        artist: r.get(2)?,
        year: r.get(3)?,
        track_count: r.get(4)?,
        duration_ms: r.get::<_, i64>(5)? as u64,
        artwork: r.get(6)?,
        format: format_label(&codec, bit_depth, sample_rate),
    })
}

fn row_to_artist(r: &Row) -> DbResult<Artist> {
    Ok(Artist { name: r.get(0)?, album_count: r.get(1)?, track_count: r.get(2)? })
}

/// "FLAC 24/96" for lossless formats, otherwise just the codec name.
pub fn format_label(codec: &str, bit_depth: Option<u8>, sample_rate: Option<u32>) -> String {
    let lossless = matches!(codec, "FLAC" | "WAV" | "AIFF" | "WavPack" | "APE" | "AAC/ALAC");
    match (lossless, bit_depth, sample_rate) {
        (true, Some(b), Some(sr)) => {
            let khz = sr as f64 / 1000.0;
            let khz = if khz.fract() == 0.0 { format!("{khz:.0}") } else { format!("{khz:.1}") };
            format!("{codec} {b}/{khz}")
        }
        _ => codec.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn meta(path: &str, title: &str, artist: &str, album: &str, n: u32) -> TrackMeta {
        TrackMeta {
            path: path.into(),
            title: title.into(),
            artist: artist.into(),
            album_artist: artist.into(),
            album: album.into(),
            track_no: Some(n),
            duration_ms: 180_000,
            codec: "FLAC".into(),
            bit_depth: Some(16),
            sample_rate: Some(44_100),
            ..Default::default()
        }
    }

    fn sample_db() -> Db {
        let mut db = Db::open_in_memory().unwrap();
        db.upsert_tracks(&[
            meta("/m/a/1.flac", "Come Together", "The Beatles", "Abbey Road", 1),
            meta("/m/a/2.flac", "Something", "The Beatles", "Abbey Road", 2),
            meta("/m/b/1.flac", "Café Del Mar", "Energy 52", "Café Del Mar", 1),
            meta("/m/c/1.flac", "Teardrop", "Massive Attack", "Mezzanine", 1),
        ])
        .unwrap();
        db
    }

    #[test]
    fn migrations_are_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("lib.db");
        Db::open(&p).unwrap();
        let db = Db::open(&p).unwrap();
        let v: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v as usize, MIGRATIONS.len());
    }

    #[test]
    fn groups_tracks_into_albums_in_track_order() {
        let db = sample_db();
        let stats = db.stats().unwrap();
        assert_eq!((stats.tracks, stats.albums, stats.artists), (4, 3, 3));
        let abbey = db.albums().unwrap().into_iter().find(|a| a.title == "Abbey Road").unwrap();
        assert_eq!(abbey.track_count, 2);
        assert_eq!(abbey.format, "FLAC 16/44.1");
        let titles: Vec<_> = db.album_tracks(abbey.id).unwrap().into_iter().map(|t| t.meta.title).collect();
        assert_eq!(titles, ["Come Together", "Something"]);
    }

    #[test]
    fn upsert_updates_existing_path_instead_of_duplicating() {
        let mut db = sample_db();
        let mut m = meta("/m/a/1.flac", "Come Together (Remaster)", "The Beatles", "Abbey Road", 1);
        m.mtime = 99;
        db.upsert_tracks(&[m]).unwrap();
        assert_eq!(db.stats().unwrap().tracks, 4);
        assert_eq!(db.known_files().unwrap()["/m/a/1.flac"].0, 99);
    }

    #[test]
    fn search_matches_word_prefixes_across_fields_and_ignores_accents() {
        let db = sample_db();
        let r = db.search("beat abb", 50).unwrap();
        assert_eq!(r.tracks.len(), 2);
        assert_eq!(r.albums.len(), 1);
        assert_eq!(r.artists[0].name, "The Beatles");

        let r = db.search("cafe", 50).unwrap();
        assert_eq!(r.tracks[0].meta.title, "Café Del Mar");

        // Title matches rank above album/artist-only matches.
        let r = db.search("tear", 50).unwrap();
        assert_eq!(r.tracks[0].meta.title, "Teardrop");
    }

    #[test]
    fn search_is_safe_with_fts_syntax_in_input() {
        let db = sample_db();
        for q in ["\"", "AND", "a OR", "*", "NEAR(", "-x", "title:foo", ""] {
            assert!(db.search(q, 10).is_ok(), "query {q:?} errored");
        }
    }

    #[test]
    fn removing_last_track_removes_album_and_search_entry() {
        let mut db = sample_db();
        db.remove_paths(&["/m/c/1.flac".into()]).unwrap();
        assert_eq!(db.stats().unwrap().albums, 2);
        assert!(db.search("teardrop", 10).unwrap().tracks.is_empty());
    }

    #[test]
    fn tracks_by_ids_keeps_requested_order() {
        let db = sample_db();
        let ids: Vec<i64> = db.tracks(10, 0).unwrap().iter().map(|t| t.id).rev().collect();
        let got: Vec<i64> = db.tracks_by_ids(&ids).unwrap().iter().map(|t| t.id).collect();
        assert_eq!(got, ids);
    }

    #[test]
    fn format_labels() {
        assert_eq!(format_label("FLAC", Some(24), Some(96_000)), "FLAC 24/96");
        assert_eq!(format_label("FLAC", Some(16), Some(44_100)), "FLAC 16/44.1");
        assert_eq!(format_label("MP3", None, Some(44_100)), "MP3");
    }
}
