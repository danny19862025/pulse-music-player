//! Audio output backends. The real-time callback only pops samples from a
//! lock-free ring buffer, applies volume and counts frames — it never locks,
//! allocates or decodes.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use serde::Serialize;

use super::renderer::OutputFormat;

pub type SampleConsumer = rtrb::Consumer<f32>;

/// State shared between the engine thread and the real-time callback.
#[derive(Default)]
pub struct Shared {
    pub paused: AtomicBool,
    /// Linear volume 0..=1 as f32 bits.
    volume: AtomicU32,
    /// Set by the engine; the callback discards everything buffered, then clears it.
    pub flush: AtomicBool,
    /// Frames actually sent to the device since the output opened.
    pub played_frames: AtomicU64,
    pub underruns: AtomicU64,
    /// Set when the device fails (unplugged, taken by another app…).
    pub failed: AtomicBool,
    /// Bit-perfect: volume is not applied.
    pub bit_perfect: AtomicBool,
}

impl Shared {
    pub fn new() -> Arc<Self> {
        let s = Self::default();
        s.volume.store(1.0f32.to_bits(), Ordering::Relaxed);
        Arc::new(s)
    }

    pub fn set_volume(&self, v: f32) {
        self.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }
}

/// Real-time fill routine shared by every backend. `gain` holds the smoothed volume.
pub fn fill_from_ring(out: &mut [f32], channels: usize, ring: &mut SampleConsumer, shared: &Shared, gain: &mut f32) {
    if shared.flush.load(Ordering::Acquire) {
        let n = ring.slots();
        if let Ok(c) = ring.read_chunk(n) {
            c.commit_all();
        }
        shared.flush.store(false, Ordering::Release);
    }
    if shared.paused.load(Ordering::Relaxed) {
        out.fill(0.0);
        return;
    }
    let avail = ring.slots() - ring.slots() % channels;
    let n = avail.min(out.len() - out.len() % channels);
    if let Ok(chunk) = ring.read_chunk(n) {
        let (a, b) = chunk.as_slices();
        out[..a.len()].copy_from_slice(a);
        out[a.len()..a.len() + b.len()].copy_from_slice(b);
        chunk.commit_all();
    }
    if n < out.len() {
        out[n..].fill(0.0);
        if n > 0 {
            shared.underruns.fetch_add(1, Ordering::Relaxed);
        }
    }
    if !shared.bit_perfect.load(Ordering::Relaxed) {
        // One-pole smoothing per frame avoids clicks when the volume changes.
        let target = shared.volume() * shared.volume(); // perceptual (squared) curve
        for frame in out[..n].chunks_exact_mut(channels) {
            *gain += (target - *gain) * 0.002;
            for s in frame {
                *s *= *gain;
            }
        }
    }
    shared.played_frames.fetch_add((n / channels) as u64, Ordering::Relaxed);
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// An open output. Dropping it stops playback and releases the device.
pub trait Output {
    fn format(&self) -> OutputFormat;
    fn description(&self) -> String;
}

/// Opens outputs. Abstracted so the engine can be tested without a sound card.
pub trait OutputFactory: Send {
    /// Shared mode at the device's own rate.
    fn open_shared(
        &mut self,
        device: Option<&str>,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String>;
    /// Exclusive (bit-perfect) mode at exactly `format`.
    fn open_exclusive(
        &mut self,
        device: Option<&str>,
        format: OutputFormat,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String>;
}

// ───────────────────────────── cpal (shared mode) ─────────────────────────────

pub mod cpal_backend {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample};

    pub struct CpalOutput {
        _stream: cpal::Stream,
        format: OutputFormat,
        name: String,
    }

    impl Output for CpalOutput {
        fn format(&self) -> OutputFormat {
            self.format
        }
        fn description(&self) -> String {
            format!("{} (shared, {} Hz)", self.name, self.format.rate)
        }
    }

    pub fn list_devices() -> Vec<DeviceInfo> {
        let host = cpal::default_host();
        let default_id = host.default_output_device().and_then(|d| d.id().ok()).map(|i| i.to_string());
        host.output_devices()
            .map(|it| {
                it.filter_map(|d| {
                    let id = d.id().ok()?.to_string();
                    let name = d.description().ok().map(|x| x.name().to_string()).unwrap_or_else(|| id.clone());
                    Some(DeviceInfo { is_default: Some(&id) == default_id.as_ref(), id, name })
                })
                .collect()
            })
            .unwrap_or_default()
    }

    pub fn find_device(id: Option<&str>) -> Option<cpal::Device> {
        let host = cpal::default_host();
        match id {
            Some(id) => host
                .output_devices()
                .ok()?
                .find(|d| d.id().ok().map(|i| i.to_string()).as_deref() == Some(id))
                .or_else(|| host.default_output_device()),
            None => host.default_output_device(),
        }
    }

    pub fn open(device: Option<&str>, ring: SampleConsumer, shared: Arc<Shared>) -> Result<Box<dyn Output>, String> {
        let dev = find_device(device).ok_or("no audio output device found")?;
        let name = dev.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "Output".into());
        let supported = dev.default_output_config().map_err(|e| e.to_string())?;
        let sample_format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let format = OutputFormat { rate: config.sample_rate, channels: config.channels as usize };
        shared.bit_perfect.store(false, Ordering::Relaxed);
        let stream = match sample_format {
            SampleFormat::F32 => build::<f32>(&dev, &config, ring, shared),
            SampleFormat::I16 => build::<i16>(&dev, &config, ring, shared),
            SampleFormat::I32 => build::<i32>(&dev, &config, ring, shared),
            other => return Err(format!("unsupported device sample format {other:?}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Box::new(CpalOutput { _stream: stream, format, name }))
    }

    fn build<T>(
        dev: &cpal::Device,
        config: &cpal::StreamConfig,
        mut ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<cpal::Stream, String>
    where
        T: SizedSample + FromSample<f32>,
    {
        let channels = config.channels as usize;
        let err_shared = shared.clone();
        let mut gain = shared.volume() * shared.volume();
        let mut scratch: Vec<f32> = vec![0.0; 16_384];
        dev.build_output_stream::<T, _, _>(
            *config,
            move |data: &mut [T], _| {
                if scratch.len() < data.len() {
                    // Only happens if the device changes its period; one-off allocation.
                    scratch.resize(data.len(), 0.0);
                }
                let buf = &mut scratch[..data.len()];
                fill_from_ring(buf, channels, &mut ring, &shared, &mut gain);
                for (d, s) in data.iter_mut().zip(buf.iter()) {
                    *d = T::from_sample(*s);
                }
            },
            move |e| {
                log::error!("output stream error: {e}");
                err_shared.failed.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| e.to_string())
    }
}

// ───────────────────────────── WASAPI exclusive ─────────────────────────────

#[cfg(windows)]
pub mod wasapi_exclusive {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::thread::JoinHandle;
    use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

    pub struct ExclusiveOutput {
        stop: Arc<AtomicBool>,
        thread: Option<JoinHandle<()>>,
        format: OutputFormat,
        name: String,
        bits: u16,
    }

    impl Output for ExclusiveOutput {
        fn format(&self) -> OutputFormat {
            self.format
        }
        fn description(&self) -> String {
            format!("{} (exclusive, {}-bit / {} Hz)", self.name, self.bits, self.format.rate)
        }
    }

    impl Drop for ExclusiveOutput {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    /// How samples are packed for the device.
    #[derive(Clone, Copy)]
    enum Packing {
        I16,
        /// 24 valid bits in a 32-bit container.
        I24In32,
        I32,
        F32,
    }

    pub fn open(
        device: Option<&str>,
        format: OutputFormat,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(String, u16), String>>();
        let device = device.map(str::to_string);
        let thread_stop = stop.clone();
        let thread = std::thread::Builder::new()
            .name("wasapi-exclusive".into())
            .spawn(move || {
                if let Err(e) = run(device, format, ring, shared.clone(), thread_stop, &ready_tx) {
                    let _ = ready_tx.send(Err(e.clone()));
                    log::error!("exclusive output stopped: {e}");
                    shared.failed.store(true, Ordering::Relaxed);
                }
            })
            .map_err(|e| e.to_string())?;
        match ready_rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok((name, bits))) => Ok(Box::new(ExclusiveOutput { stop, thread: Some(thread), format, name, bits })),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err("timed out opening exclusive output".into())
            }
        }
    }

    fn run(
        device_id: Option<String>,
        format: OutputFormat,
        mut ring: SampleConsumer,
        shared: Arc<Shared>,
        stop: Arc<AtomicBool>,
        ready: &std::sync::mpsc::Sender<Result<(String, u16), String>>,
    ) -> Result<(), String> {
        let e = |x: wasapi::WasapiError| x.to_string();
        let _ = wasapi::initialize_mta();
        let enumerator = DeviceEnumerator::new().map_err(e)?;
        let device = match &device_id {
            Some(id) => {
                find_by_id(&enumerator, id).unwrap_or(enumerator.get_default_device(Direction::Render).map_err(e)?)
            }
            None => enumerator.get_default_device(Direction::Render).map_err(e)?,
        };
        let name = device.get_friendlyname().unwrap_or_else(|_| "Output".into());
        let mut client = device.get_iaudioclient().map_err(e)?;
        let ch = format.channels;

        // Prefer the deepest integer format the DAC accepts; all are lossless for ≤24-bit sources.
        let candidates = [
            (Packing::I24In32, WaveFormat::new(32, 24, SampleType::Int, format.rate as usize, ch, None)),
            (Packing::I32, WaveFormat::new(32, 32, SampleType::Int, format.rate as usize, ch, None)),
            (Packing::I16, WaveFormat::new(16, 16, SampleType::Int, format.rate as usize, ch, None)),
            (Packing::F32, WaveFormat::new(32, 32, SampleType::Float, format.rate as usize, ch, None)),
        ];
        let (packing, wf) = candidates
            .into_iter()
            .find_map(|(p, f)| client.is_supported_exclusive_with_quirks(&f).ok().map(|f| (p, f)))
            .ok_or_else(|| format!("device does not support {} Hz / {} ch in exclusive mode", format.rate, ch))?;
        let bits = wf.get_validbitspersample();
        let block_align = wf.get_blockalign() as usize;

        let (_, min_period) = client.get_device_period().map_err(e)?;
        let period = client.calculate_aligned_period_near(min_period * 2, Some(128), &wf).map_err(e)?;
        let mode = StreamMode::EventsExclusive { period_hns: period };
        if client.initialize_client(&wf, Direction::Render, mode, None).is_err() {
            // Buffer alignment quirk: retry with the device's reported size.
            let frames = client.get_buffer_size().map_err(e)?;
            let aligned = wasapi::calculate_period_100ns(frames as i64, format.rate as i64);
            client = device.get_iaudioclient().map_err(e)?;
            client
                .initialize_client(&wf, Direction::Render, StreamMode::EventsExclusive { period_hns: aligned }, None)
                .map_err(|x| format!("exclusive mode unavailable (another app may be using the device): {x}"))?;
        }
        let event = client.set_get_eventhandle().map_err(e)?;
        let render = client.get_audiorenderclient().map_err(e)?;
        shared.bit_perfect.store(true, Ordering::Relaxed);

        let mut floats: Vec<f32> = Vec::new();
        let mut bytes: Vec<u8> = Vec::new();
        let mut unused_gain = 1.0;
        let mut write = |frames: usize, floats: &mut Vec<f32>, bytes: &mut Vec<u8>| -> Result<(), String> {
            floats.resize(frames * ch, 0.0);
            fill_from_ring(floats, ch, &mut ring, &shared, &mut unused_gain);
            bytes.clear();
            bytes.reserve(frames * block_align);
            for &s in floats.iter() {
                match packing {
                    Packing::I16 => bytes
                        .extend_from_slice(&((s * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16).to_le_bytes()),
                    Packing::I24In32 => {
                        let v = (s as f64 * 8_388_608.0).round().clamp(-8_388_608.0, 8_388_607.0) as i32;
                        bytes.extend_from_slice(&(v << 8).to_le_bytes());
                    }
                    Packing::I32 => {
                        let v = (s as f64 * 2_147_483_648.0).round().clamp(-2_147_483_648.0, 2_147_483_647.0) as i32;
                        bytes.extend_from_slice(&v.to_le_bytes());
                    }
                    Packing::F32 => bytes.extend_from_slice(&s.to_le_bytes()),
                }
            }
            render.write_to_device(bytes, None).map_err(|x| x.to_string())
        };

        let initial = client.get_available_space_in_frames().map_err(e)? as usize;
        write(initial, &mut floats, &mut bytes)?;
        client.start_stream().map_err(e)?;
        let _ = ready.send(Ok((name, bits)));

        while !stop.load(Ordering::Relaxed) {
            if event.wait_for_event(500).is_err() {
                continue;
            }
            let frames = client.get_available_space_in_frames().map_err(e)? as usize;
            if frames > 0 {
                write(frames, &mut floats, &mut bytes)?;
            }
        }
        let _ = client.stop_stream();
        shared.bit_perfect.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn find_by_id(enumerator: &DeviceEnumerator, id: &str) -> Option<wasapi::Device> {
        let coll = enumerator.get_device_collection(Direction::Render).ok()?;
        let n = coll.get_nbr_devices().ok()?;
        (0..n)
            .filter_map(|i| coll.get_device_at_index(i).ok())
            .find(|d| d.get_id().ok().is_some_and(|wid| id.ends_with(&wid) || id == wid))
    }
}

/// The real backends: cpal for shared mode, WASAPI for exclusive.
pub struct SystemOutputs;

impl OutputFactory for SystemOutputs {
    fn open_shared(
        &mut self,
        device: Option<&str>,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String> {
        cpal_backend::open(device, ring, shared)
    }

    #[allow(unused_variables)]
    fn open_exclusive(
        &mut self,
        device: Option<&str>,
        format: OutputFormat,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String> {
        #[cfg(windows)]
        {
            wasapi_exclusive::open(device, format, ring, shared)
        }
        #[cfg(not(windows))]
        {
            Err("exclusive mode is only available on Windows for now".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_plays_pauses_flushes_and_counts_frames() {
        let shared = Shared::new();
        shared.bit_perfect.store(true, Ordering::Relaxed); // no volume shaping, exact values
        let (mut tx, mut rx) = rtrb::RingBuffer::<f32>::new(64);
        for i in 0..16 {
            tx.push(i as f32).unwrap();
        }
        let mut out = [9.0f32; 8];
        let mut g = 1.0;
        fill_from_ring(&mut out, 2, &mut rx, &shared, &mut g);
        assert_eq!(out, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert_eq!(shared.played_frames.load(Ordering::Relaxed), 4);

        shared.paused.store(true, Ordering::Relaxed);
        fill_from_ring(&mut out, 2, &mut rx, &shared, &mut g);
        assert_eq!(out, [0.0; 8]);
        assert_eq!(rx.slots(), 8, "paused output consumes nothing");

        shared.paused.store(false, Ordering::Relaxed);
        shared.flush.store(true, Ordering::Relaxed);
        fill_from_ring(&mut out, 2, &mut rx, &shared, &mut g);
        assert_eq!(rx.slots(), 0);
        assert!(!shared.flush.load(Ordering::Relaxed));
        assert_eq!(out, [0.0; 8], "flushed audio is never played");
    }

    #[test]
    fn volume_is_smoothed_not_stepped() {
        let shared = Shared::new();
        shared.set_volume(0.0);
        let (mut tx, mut rx) = rtrb::RingBuffer::<f32>::new(4096);
        for _ in 0..2048 {
            tx.push(1.0).unwrap();
        }
        let mut g = 1.0;
        let mut out = vec![0.0f32; 2048];
        fill_from_ring(&mut out, 1, &mut rx, &shared, &mut g);
        assert!(out[0] > 0.99, "starts near the old volume");
        assert!(out[2047] < 0.05, "ends near the new volume");
        assert!(out.windows(2).all(|w| w[1] <= w[0]), "monotonic ramp");
    }
}
