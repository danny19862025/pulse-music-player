mod common;

use std::fs;

use common::{FAKE_PNG, Fixture, write_tagged};
use resonance_lib::library::{Db, scanner};

fn noop(_: scanner::ScanProgress) {}

#[test]
fn scans_tags_artwork_and_replaygain_from_real_files() {
    let music = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let a = music.path().join("Fixture Band/Fixture Album");
    write_tagged(
        &a.join("01.wav"),
        &Fixture {
            title: "First",
            track: 1,
            cover: Some(FAKE_PNG),
            rg_track_gain: Some("-6.50 dB"),
            ..Default::default()
        },
    );
    write_tagged(
        &a.join("02.wav"),
        &Fixture { title: "Second", track: 2, cover: Some(FAKE_PNG), ..Default::default() },
    );
    fs::write(a.join("cover.jpg"), b"not audio").unwrap();
    fs::write(a.join("notes.txt"), b"ignored").unwrap();

    let mut db = Db::open_in_memory().unwrap();
    let r = scanner::scan(&mut db, &[music.path().to_path_buf()], cache.path(), noop).unwrap();
    assert_eq!((r.added, r.updated, r.removed), (2, 0, 0));
    assert!(r.errors.is_empty(), "{:?}", r.errors);

    let albums = db.albums().unwrap();
    assert_eq!(albums.len(), 1);
    assert_eq!(albums[0].title, "Fixture Album");
    assert_eq!(albums[0].format, "WAV 16/44.1");

    let tracks = db.album_tracks(albums[0].id).unwrap();
    assert_eq!(tracks[0].meta.title, "First");
    assert_eq!(tracks[0].meta.rg_track_gain, Some(-6.5));
    assert_eq!(tracks[0].meta.year, Some(2024));
    assert!((450..=550).contains(&tracks[0].meta.duration_ms), "{}", tracks[0].meta.duration_ms);

    // Same cover on both tracks is cached once.
    let art = tracks[0].meta.artwork.clone().expect("artwork cached");
    assert!(art.ends_with(".png"));
    assert_eq!(tracks[1].meta.artwork.as_deref(), Some(art.as_str()));
    assert_eq!(fs::read_dir(cache.path()).unwrap().count(), 1);
}

#[test]
fn rescans_are_incremental_and_handle_changes_and_deletions() {
    let music = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    let roots = [music.path().to_path_buf()];
    for i in 1..=3 {
        write_tagged(
            &music.path().join(format!("{i}.wav")),
            &Fixture { title: "Song", track: i, ..Default::default() },
        );
    }
    let mut db = Db::open_in_memory().unwrap();
    scanner::scan(&mut db, &roots, cache.path(), noop).unwrap();

    // Nothing changed → nothing re-read.
    let r = scanner::scan(&mut db, &roots, cache.path(), noop).unwrap();
    assert_eq!((r.added, r.updated, r.removed, r.unchanged), (0, 0, 0, 3));

    // Change one (size differs), delete one, add one.
    write_tagged(&music.path().join("1.wav"), &Fixture { title: "Song (edit)", seconds: 0.7, ..Default::default() });
    fs::remove_file(music.path().join("2.wav")).unwrap();
    write_tagged(&music.path().join("4.wav"), &Fixture { title: "New", track: 4, ..Default::default() });
    let r = scanner::scan(&mut db, &roots, cache.path(), noop).unwrap();
    assert_eq!((r.added, r.updated, r.removed, r.unchanged), (1, 1, 1, 1));
    assert_eq!(db.stats().unwrap().tracks, 3);
    assert_eq!(db.search("edit", 10).unwrap().tracks.len(), 1);
}

#[test]
fn unreadable_files_are_reported_not_fatal() {
    let music = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    fs::write(music.path().join("broken.flac"), b"definitely not flac").unwrap();
    write_tagged(&music.path().join("ok.wav"), &Fixture::default());

    let mut db = Db::open_in_memory().unwrap();
    let r = scanner::scan(&mut db, &[music.path().to_path_buf()], cache.path(), noop).unwrap();
    assert_eq!(r.added, 1);
    assert_eq!(r.errors.len(), 1);
    assert!(r.errors[0].0.ends_with("broken.flac"));
}

#[test]
fn forgetting_a_root_only_removes_its_tracks() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    write_tagged(&a.path().join("x.wav"), &Fixture { album: "A", ..Default::default() });
    write_tagged(&b.path().join("y.wav"), &Fixture { album: "B", ..Default::default() });
    let mut db = Db::open_in_memory().unwrap();
    scanner::scan(&mut db, &[a.path().into(), b.path().into()], cache.path(), noop).unwrap();

    assert_eq!(scanner::forget_root(&mut db, a.path()).unwrap(), 1);
    let albums: Vec<_> = db.albums().unwrap().into_iter().map(|a| a.title).collect();
    assert_eq!(albums, ["B"]);
}

#[test]
fn shared_cover_art_survives_parallel_scanning() {
    // Many tracks with the same cover, read in parallel, must all get it.
    let music = tempfile::tempdir().unwrap();
    let cache = tempfile::tempdir().unwrap();
    for i in 1..=40 {
        write_tagged(
            &music.path().join(format!("{i:02}.wav")),
            &Fixture { track: i, seconds: 0.05, cover: Some(FAKE_PNG), ..Default::default() },
        );
    }
    let mut db = Db::open_in_memory().unwrap();
    scanner::scan(&mut db, &[music.path().to_path_buf()], cache.path(), noop).unwrap();
    let tracks = db.tracks(100, 0).unwrap();
    assert_eq!(tracks.len(), 40);
    assert!(tracks.iter().all(|t| t.meta.artwork.is_some()), "every track has its cover");
    let files: Vec<_> = fs::read_dir(cache.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(files.len(), 1, "one cached file, no leftover temp files: {files:?}");
}
