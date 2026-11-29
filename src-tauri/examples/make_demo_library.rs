//! Generates a small demo library of tagged WAV files with cover art, for
//! trying the app without real music. All names are fictional; audio is
//! quiet sine-wave chords.
//!
//!     cargo run --example make_demo_library -- <output folder>

use std::io::Write;
use std::path::Path;

use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{ItemKey, Tag, TagExt, TagType};

/// (album, artist, year, cover colour, track titles)
type DemoAlbum = (&'static str, &'static str, u32, [u8; 3], &'static [&'static str]);

const ALBUMS: &[DemoAlbum] = &[
    (
        "Harbour Lights",
        "The Quiet Engines",
        2021,
        [255, 107, 74],
        &["Opening Weather", "Signal Fires", "Small Hours", "Copper Sky"],
    ),
    ("Paper Satellites", "Mira Okonkwo", 2019, [46, 196, 182], &["Orbit Lines", "Driftwood", "Second Sun"]),
    (
        "Glass Orchard",
        "Elan Vire",
        2023,
        [157, 78, 221],
        &["Lamplight", "Undertow", "Kites Over Water", "Slow Arc", "Afterglow"],
    ),
    ("Night Market", "Saffron Lane", 2022, [249, 132, 74], &["Lanterns", "Paper Tigers", "Last Tram"]),
];

fn main() {
    let out = std::env::args().nth(1).expect("usage: make_demo_library <output folder>");
    let out = Path::new(&out);
    for (ai, (album, artist, year, colour, titles)) in ALBUMS.iter().enumerate() {
        let dir = out.join(artist).join(album);
        std::fs::create_dir_all(&dir).unwrap();
        let cover = png_gradient(300, *colour);
        for (i, title) in titles.iter().enumerate() {
            let path = dir.join(format!("{:02} {title}.wav", i + 1));
            // Consecutive tracks continue the same tone so gapless joins are audible as seamless.
            let rate = if ai == 2 { 96_000 } else { 44_100 };
            write_tone(&path, rate, 6.0, 220.0 * (1.0 + ai as f32 * 0.25), i as u32);
            let mut tag = Tag::new(TagType::Id3v2);
            tag.insert_text(ItemKey::TrackTitle, (*title).into());
            tag.insert_text(ItemKey::TrackArtist, (*artist).into());
            tag.insert_text(ItemKey::AlbumArtist, (*artist).into());
            tag.insert_text(ItemKey::AlbumTitle, (*album).into());
            tag.insert_text(ItemKey::TrackNumber, (i + 1).to_string());
            tag.insert_text(ItemKey::RecordingDate, year.to_string());
            tag.insert_text(ItemKey::Genre, "Demo".into());
            tag.insert_text(ItemKey::ReplayGainTrackGain, format!("{:.2} dB", -3.0 - ai as f32));
            tag.insert_text(ItemKey::ReplayGainAlbumGain, format!("{:.2} dB", -3.5 - ai as f32));
            tag.push_picture(
                Picture::unchecked(cover.clone()).pic_type(PictureType::CoverFront).mime_type(MimeType::Png).build(),
            );
            tag.save_to_path(&path, WriteOptions::default()).unwrap();
            println!("{}", path.display());
        }
    }
}

/// A quiet two-note chord; `segment` offsets the phase so tracks join continuously.
fn write_tone(path: &Path, rate: u32, secs: f32, freq: f32, segment: u32) {
    let spec =
        hound::WavSpec { channels: 2, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    let frames = (secs * rate as f32) as u64;
    let start = segment as u64 * frames;
    for n in start..start + frames {
        let t = n as f64 / rate as f64;
        let v = ((t * freq as f64 * std::f64::consts::TAU).sin()
            + (t * freq as f64 * 1.5 * std::f64::consts::TAU).sin())
            * 0.12;
        let s = (v * i16::MAX as f64) as i16;
        w.write_sample(s).unwrap();
        w.write_sample(s).unwrap();
    }
    w.finalize().unwrap();
}

/// Minimal valid PNG (RGB, uncompressed deflate blocks): diagonal gradient from `c` to dark.
fn png_gradient(size: u32, c: [u8; 3]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((size * 3 + 1) * size) as usize);
    for y in 0..size {
        raw.push(0); // filter: none
        for x in 0..size {
            let t = (x + y) as f32 / (2 * size) as f32;
            for ch in c {
                raw.push((ch as f32 * (1.0 - t) + 20.0 * t) as u8);
            }
        }
    }
    // zlib stream with stored (uncompressed) blocks
    let mut z = vec![0x78, 0x01];
    for (i, chunk) in raw.chunks(65_535).enumerate() {
        let last = (i + 1) * 65_535 >= raw.len();
        z.push(last as u8);
        let len = chunk.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(chunk);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + byte as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());

    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&size.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
    chunk(&mut png, b"IHDR", &ihdr);
    chunk(&mut png, b"IDAT", &z);
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.write_all(&(data.len() as u32).to_be_bytes()).unwrap();
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.write_all(&body).unwrap();
    out.write_all(&crc32(&body).to_be_bytes()).unwrap();
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}
