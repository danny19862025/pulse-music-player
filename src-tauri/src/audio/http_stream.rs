//! Progressive HTTP source for the decoder: a background thread downloads the
//! file while the decoder reads; reads only wait if they get ahead of the
//! download. Used for your own media server (Jellyfin / Subsonic); streamed
//! audio goes through Resonance's normal engine (gapless, ReplayGain, EQ…).
//!
//! Recently opened/prefetched streams are kept in a small cache so the next
//! track can start downloading before the current one ends (gapless).

use std::collections::VecDeque;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

/// Where to fetch a remote track and how to authenticate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RemoteSpec {
    pub url: String,
    /// Extra request headers (e.g. a server token), never logged.
    pub headers: Vec<(String, String)>,
    /// File extension hint for the decoder ("flac", "mp3"…).
    pub ext: Option<String>,
}

#[derive(Default)]
struct Buf {
    data: Vec<u8>,
    total: Option<u64>,
    done: bool,
    error: Option<String>,
}

struct Shared {
    buf: Mutex<Buf>,
    ready: Condvar,
}

/// Keep this many recent streams in memory (current + next + previous).
const CACHE_SIZE: usize = 3;
/// Give up waiting for data after this long without progress.
const STALL_TIMEOUT: Duration = Duration::from_secs(30);

type Cache = Mutex<VecDeque<(RemoteSpec, Arc<Shared>)>>;

fn cache() -> &'static Cache {
    static C: OnceLock<Cache> = OnceLock::new();
    C.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Start (or reuse) the download for `spec`.
fn shared_for(spec: &RemoteSpec) -> Arc<Shared> {
    let mut c = cache().lock().unwrap();
    if let Some(i) = c.iter().position(|(s, sh)| s == spec && sh.buf.lock().unwrap().error.is_none()) {
        let entry = c.remove(i).unwrap();
        let sh = entry.1.clone();
        c.push_back(entry);
        return sh;
    }
    let sh = Arc::new(Shared { buf: Mutex::new(Buf::default()), ready: Condvar::new() });
    let (s2, spec2) = (sh.clone(), spec.clone());
    std::thread::Builder::new().name("http-stream".into()).spawn(move || download(spec2, s2)).expect("spawn downloader");
    c.push_back((spec.clone(), sh.clone()));
    while c.len() > CACHE_SIZE {
        c.pop_front();
    }
    sh
}

/// Begin downloading a track ahead of time (called when it's queued next).
pub fn prefetch(spec: &RemoteSpec) {
    let _ = shared_for(spec);
}

fn download(spec: RemoteSpec, sh: Arc<Shared>) {
    let fail = |msg: String| {
        let mut b = sh.buf.lock().unwrap();
        b.error = Some(msg);
        b.done = true;
        sh.ready.notify_all();
    };
    let client = match reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(10)).timeout(None).build() {
        Ok(c) => c,
        Err(e) => return fail(e.to_string()),
    };
    let mut req = client.get(&spec.url);
    for (k, v) in &spec.headers {
        req = req.header(k, v);
    }
    let mut resp = match req.send() {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => return fail(format!("server answered {}", r.status())),
        Err(e) => return fail(format!("couldn't reach the server: {e}")),
    };
    {
        let mut b = sh.buf.lock().unwrap();
        b.total = resp.content_length();
        if let Some(t) = b.total {
            b.data.reserve(t.min(512 << 20) as usize);
        }
    }
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        match resp.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                let mut b = sh.buf.lock().unwrap();
                b.data.extend_from_slice(&chunk[..n]);
                sh.ready.notify_all();
            }
            Err(e) => return fail(format!("download interrupted: {e}")),
        }
    }
    let mut b = sh.buf.lock().unwrap();
    if b.total.is_none() {
        b.total = Some(b.data.len() as u64);
    }
    b.done = true;
    sh.ready.notify_all();
}

pub struct HttpStream {
    sh: Arc<Shared>,
    pos: u64,
}

impl HttpStream {
    pub fn open(spec: &RemoteSpec) -> io::Result<Self> {
        let s = Self { sh: shared_for(spec), pos: 0 };
        // Wait for the response headers (or the first bytes) so errors surface now.
        let b = s.sh.buf.lock().unwrap();
        let (b, _) = s
            .sh
            .ready
            .wait_timeout_while(b, STALL_TIMEOUT, |b| b.total.is_none() && b.data.is_empty() && !b.done)
            .unwrap();
        if let Some(e) = &b.error {
            return Err(io::Error::other(e.clone()));
        }
        drop(b);
        Ok(s)
    }
}

impl Read for HttpStream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        let b = self.sh.buf.lock().unwrap();
        let pos = self.pos as usize;
        let (b, timeout) = self
            .sh
            .ready
            .wait_timeout_while(b, STALL_TIMEOUT, |b| b.data.len() <= pos && !b.done)
            .unwrap();
        if b.data.len() <= pos {
            if let Some(e) = &b.error {
                return Err(io::Error::other(e.clone()));
            }
            if timeout.timed_out() && !b.done {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "the server stopped sending data"));
            }
            return Ok(0); // end of file
        }
        let n = (b.data.len() - pos).min(out.len());
        out[..n].copy_from_slice(&b.data[pos..pos + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for HttpStream {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let total = self.sh.buf.lock().unwrap().total;
        let new = match to {
            SeekFrom::Start(p) => p as i64,
            SeekFrom::Current(d) => self.pos as i64 + d,
            SeekFrom::End(d) => total.ok_or_else(|| io::Error::other("length unknown"))? as i64 + d,
        };
        if new < 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "seek before start"));
        }
        // Seeking ahead of the download is fine: reads wait until the bytes arrive.
        self.pos = new as u64;
        Ok(self.pos)
    }
}

impl symphonia::core::io::MediaSource for HttpStream {
    fn is_seekable(&self) -> bool {
        self.sh.buf.lock().unwrap().total.is_some()
    }
    fn byte_len(&self) -> Option<u64> {
        self.sh.buf.lock().unwrap().total
    }
}
