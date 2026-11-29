//! Local playlists and M3U/M3U8 import/export.

use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use super::db::{Db, DbResult};
use super::model::Track;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub track_count: u32,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub playlist_id: i64,
    pub matched: usize,
    /// Entries whose file isn't in the library.
    pub missing: Vec<String>,
}

impl Db {
    pub fn playlists(&self) -> DbResult<Vec<Playlist>> {
        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.name, COUNT(i.track_id), COALESCE(SUM(t.duration_ms), 0)
             FROM playlists p LEFT JOIN playlist_items i ON i.playlist_id = p.id
             LEFT JOIN tracks t ON t.id = i.track_id
             GROUP BY p.id ORDER BY p.name COLLATE NOCASE",
        )?;
        stmt.query_map([], |r| {
            Ok(Playlist {
                id: r.get(0)?,
                name: r.get(1)?,
                track_count: r.get(2)?,
                duration_ms: r.get::<_, i64>(3)? as u64,
            })
        })?
        .collect()
    }

    pub fn create_playlist(&self, name: &str) -> DbResult<i64> {
        self.conn.execute("INSERT INTO playlists (name) VALUES (?1)", [name.trim()])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn rename_playlist(&self, id: i64, name: &str) -> DbResult<()> {
        self.conn.execute(
            "UPDATE playlists SET name = ?2, updated_at = unixepoch() WHERE id = ?1",
            params![id, name.trim()],
        )?;
        Ok(())
    }

    pub fn delete_playlist(&self, id: i64) -> DbResult<()> {
        self.conn.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn playlist_track_ids(&self, id: i64) -> DbResult<Vec<i64>> {
        let mut stmt =
            self.conn.prepare("SELECT track_id FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")?;
        stmt.query_map([id], |r| r.get(0))?.collect()
    }

    pub fn playlist_tracks(&self, id: i64) -> DbResult<Vec<Track>> {
        self.tracks_by_ids_with_duplicates(&self.playlist_track_ids(id)?)
    }

    /// Like `tracks_by_ids` but keeps repeated ids (a playlist may contain a track twice).
    fn tracks_by_ids_with_duplicates(&self, ids: &[i64]) -> DbResult<Vec<Track>> {
        let unique = self.tracks_by_ids(ids)?;
        Ok(ids.iter().filter_map(|id| unique.iter().find(|t| t.id == *id).cloned()).collect())
    }

    pub fn add_to_playlist(&mut self, id: i64, track_ids: &[i64]) -> DbResult<()> {
        let tx = self.conn.transaction()?;
        let start: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1",
            [id],
            |r| r.get(0),
        )?;
        {
            let mut ins =
                tx.prepare_cached("INSERT INTO playlist_items (playlist_id, position, track_id) VALUES (?1, ?2, ?3)")?;
            for (i, t) in track_ids.iter().enumerate() {
                ins.execute(params![id, start + i as i64, t])?;
            }
        }
        tx.execute("UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1", [id])?;
        tx.commit()
    }

    /// Replace the playlist's contents (used for remove and reorder from the UI).
    pub fn set_playlist_tracks(&mut self, id: i64, track_ids: &[i64]) -> DbResult<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM playlist_items WHERE playlist_id = ?1", [id])?;
        {
            let mut ins =
                tx.prepare_cached("INSERT INTO playlist_items (playlist_id, position, track_id) VALUES (?1, ?2, ?3)")?;
            for (i, t) in track_ids.iter().enumerate() {
                ins.execute(params![id, i as i64, t])?;
            }
        }
        tx.execute("UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1", [id])?;
        tx.commit()
    }

    pub fn track_id_by_path(&self, path: &str) -> DbResult<Option<i64>> {
        self.conn.query_row("SELECT id FROM tracks WHERE path = ?1 COLLATE NOCASE", [path], |r| r.get(0)).optional()
    }

    /// Import an M3U/M3U8 file as a new playlist. Relative paths resolve against the file's folder.
    pub fn import_m3u(&mut self, file: &Path) -> Result<ImportReport, String> {
        let text = std::fs::read(file).map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&text)).into_owned();
        let base = file.parent().unwrap_or(Path::new("."));
        let mut report = ImportReport::default();
        let mut ids = vec![];
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if line.contains("://") {
                report.missing.push(line.to_string()); // URLs/streams aren't local files
                continue;
            }
            let p = PathBuf::from(line.replace('/', std::path::MAIN_SEPARATOR_STR));
            let full = if p.is_absolute() { p } else { base.join(p) };
            let full = normalize(&full);
            match self.track_id_by_path(&full.to_string_lossy()).map_err(|e| e.to_string())? {
                Some(id) => ids.push(id),
                None => report.missing.push(line.to_string()),
            }
        }
        let name = file.file_stem().map_or("Imported playlist".into(), |s| s.to_string_lossy().into_owned());
        report.playlist_id = self.create_playlist(&name).map_err(|e| e.to_string())?;
        self.add_to_playlist(report.playlist_id, &ids).map_err(|e| e.to_string())?;
        report.matched = ids.len();
        Ok(report)
    }

    /// Export as extended M3U8 (UTF-8, absolute paths).
    pub fn export_m3u(&self, id: i64, file: &Path) -> Result<usize, String> {
        let tracks = self.playlist_tracks(id).map_err(|e| e.to_string())?;
        let mut out = String::from("#EXTM3U\n");
        for t in &tracks {
            out.push_str(&format!(
                "#EXTINF:{},{} - {}\n{}\n",
                t.meta.duration_ms / 1000,
                t.meta.artist,
                t.meta.title,
                t.meta.path
            ));
        }
        std::fs::write(file, out).map_err(|e| e.to_string())?;
        Ok(tracks.len())
    }
}

/// Resolve `.` and `..` without touching the filesystem.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::model::TrackMeta;

    fn db_with(paths: &[&str]) -> Db {
        let mut db = Db::open_in_memory().unwrap();
        let metas: Vec<TrackMeta> = paths
            .iter()
            .enumerate()
            .map(|(i, p)| TrackMeta {
                path: p.to_string(),
                title: format!("T{i}"),
                artist: "A".into(),
                album_artist: "A".into(),
                album: "Al".into(),
                duration_ms: 60_000,
                codec: "FLAC".into(),
                ..Default::default()
            })
            .collect();
        db.upsert_tracks(&metas).unwrap();
        db
    }

    #[test]
    fn create_add_reorder_and_delete() {
        let mut db = db_with(&["/m/1.flac", "/m/2.flac", "/m/3.flac"]);
        let ids: Vec<i64> = db.tracks(10, 0).unwrap().iter().map(|t| t.id).collect();
        let p = db.create_playlist(" Road trip ").unwrap();
        db.add_to_playlist(p, &[ids[0], ids[1], ids[0]]).unwrap();
        assert_eq!(db.playlist_track_ids(p).unwrap(), [ids[0], ids[1], ids[0]], "duplicates allowed");
        let pl = &db.playlists().unwrap()[0];
        assert_eq!((pl.name.as_str(), pl.track_count, pl.duration_ms), ("Road trip", 3, 180_000));

        db.set_playlist_tracks(p, &[ids[2], ids[0]]).unwrap();
        assert_eq!(db.playlist_tracks(p).unwrap().iter().map(|t| t.id).collect::<Vec<_>>(), [ids[2], ids[0]]);

        db.rename_playlist(p, "Trip").unwrap();
        assert_eq!(db.playlists().unwrap()[0].name, "Trip");
        db.delete_playlist(p).unwrap();
        assert!(db.playlists().unwrap().is_empty());
    }

    #[test]
    fn deleting_a_track_removes_it_from_playlists() {
        let mut db = db_with(&["/m/1.flac", "/m/2.flac"]);
        let ids: Vec<i64> = db.tracks(10, 0).unwrap().iter().map(|t| t.id).collect();
        let p = db.create_playlist("P").unwrap();
        db.add_to_playlist(p, &ids).unwrap();
        db.remove_paths(&["/m/1.flac".into()]).unwrap();
        assert_eq!(db.playlist_track_ids(p).unwrap(), [ids[1]]);
    }

    #[test]
    fn m3u_round_trip_with_relative_paths_and_missing_entries() {
        let dir = tempfile::tempdir().unwrap();
        let music = dir.path().join("Music");
        let a = music.join("Band").join("a.flac");
        let b = music.join("Band").join("b.flac");
        let mut db = db_with(&[&a.to_string_lossy(), &b.to_string_lossy()]);

        let m3u = dir.path().join("Lists").join("Mix.m3u8");
        std::fs::create_dir_all(m3u.parent().unwrap()).unwrap();
        std::fs::write(
            &m3u,
            "\u{FEFF}#EXTM3U\n#EXTINF:60,A - T0\n../Music/Band/a.flac\n\nhttp://radio/stream\n../Music/Band/gone.flac\n../Music/Band/b.flac\n",
        )
        .unwrap();
        let r = db.import_m3u(&m3u).unwrap();
        assert_eq!(r.matched, 2);
        assert_eq!(r.missing.len(), 2);
        assert_eq!(db.playlists().unwrap()[0].name, "Mix");

        let out = dir.path().join("out.m3u8");
        assert_eq!(db.export_m3u(r.playlist_id, &out).unwrap(), 2);
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(text.starts_with("#EXTM3U\n#EXTINF:60,A - T0\n"));
        assert!(text.contains(&*b.to_string_lossy()));

        // Re-import the export: same tracks.
        let r2 = db.import_m3u(&out).unwrap();
        assert_eq!((r2.matched, r2.missing.len()), (2, 0));
    }
}
