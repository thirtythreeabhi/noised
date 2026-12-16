use crate::dsp::{AudioParams, DspEngine};
use libloading::{Library, Symbol};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

const PA_SAMPLE_FLOAT32LE: i32 = 5;
const PA_STREAM_PLAYBACK: i32 = 1;
const PA_STREAM_RECORD: i32 = 2;
const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u8 = 2;
const FRAMES_PER_CHUNK: usize = 512;
const MIC_SAMPLE_RATE: u32 = 16_000;
const MIC_CHUNK: usize = 512;

#[repr(C)]
struct PaSampleSpec {
    format: i32,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct PaBufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type PaSimpleNewFn = unsafe extern "C" fn(
    server: *const c_char,
    name: *const c_char,
    dir: i32,
    dev: *const c_char,
    stream_name: *const c_char,
    ss: *const PaSampleSpec,
    map: *const c_void,
    attr: *const PaBufferAttr,
    error: *mut c_int,
) -> *mut c_void;

type PaSimpleWriteFn = unsafe extern "C" fn(
    s: *mut c_void,
    data: *const c_void,
    bytes: usize,
    error: *mut c_int,
) -> c_int;

type PaSimpleReadFn = unsafe extern "C" fn(
    s: *mut c_void,
    data: *mut c_void,
    bytes: usize,
    error: *mut c_int,
) -> c_int;

type PaSimpleFreeFn = unsafe extern "C" fn(s: *mut c_void);
type PaStrerrorFn = unsafe extern "C" fn(error: c_int) -> *const c_char;

pub struct AudioOutput {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl AudioOutput {
    pub fn start(params: Arc<AudioParams>) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);

        // Channel to report initialization success/error from the audio thread
        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);

        let handle = thread::Builder::new()
            .name("noised-audio".to_string())
            .spawn(move || {
                if let Err(e) = run_audio_loop(params, stop_thread, tx.clone()) {
                    let _ = tx.send(Err(e));
                }
            })
            .map_err(|e| format!("Failed to spawn audio thread: {e}"))?;

        match rx.recv() {
            Ok(Ok(())) => Ok(Self {
                stop,
                handle: Some(handle),
            }),
            Ok(Err(e)) => {
                let _ = handle.join();
                Err(e)
            }
            Err(_) => {
                let _ = handle.join();
                Err("Audio thread terminated unexpectedly during startup".to_string())
            }
        }
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn run_audio_loop(
    params: Arc<AudioParams>,
    stop: Arc<AtomicBool>,
    init_tx: std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    // Load libpulse-simple.so.0 (PipeWire's pipewire-pulse or PulseAudio)
    let lib_simple = unsafe { Library::new("libpulse-simple.so.0") }
        .map_err(|e| format!("Failed to load libpulse-simple.so.0: {e}"))?;
    let lib_pulse = unsafe { Library::new("libpulse.so.0") }.ok();

    let pa_simple_new: Symbol<PaSimpleNewFn> = unsafe { lib_simple.get(b"pa_simple_new\0") }
        .map_err(|e| format!("Missing pa_simple_new: {e}"))?;
    let pa_simple_write: Symbol<PaSimpleWriteFn> = unsafe { lib_simple.get(b"pa_simple_write\0") }
        .map_err(|e| format!("Missing pa_simple_write: {e}"))?;
    let pa_simple_free: Symbol<PaSimpleFreeFn> = unsafe { lib_simple.get(b"pa_simple_free\0") }
        .map_err(|e| format!("Missing pa_simple_free: {e}"))?;
    let pa_strerror: Option<Symbol<PaStrerrorFn>> = lib_pulse
        .as_ref()
        .and_then(|l| unsafe { l.get(b"pa_strerror\0") }.ok());

    let app_name = CString::new("Noised").unwrap();
    let stream_name = CString::new("Noise Generator").unwrap();

    let ss = PaSampleSpec {
        format: PA_SAMPLE_FLOAT32LE,
        rate: SAMPLE_RATE,
        channels: CHANNELS,
    };

    // ~21ms target buffer for glitch-free playback and low latency slider response
    let attr = PaBufferAttr {
        maxlength: u32::MAX,
        tlength: (FRAMES_PER_CHUNK * CHANNELS as usize * std::mem::size_of::<f32>() * 2) as u32,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: u32::MAX,
    };

    let mut error: c_int = 0;
    let stream = unsafe {
        pa_simple_new(
            std::ptr::null(),
            app_name.as_ptr(),
            PA_STREAM_PLAYBACK,
            std::ptr::null(),
            stream_name.as_ptr(),
            &ss,
            std::ptr::null(),
            &attr,
            &mut error,
        )
    };

    if stream.is_null() {
        let msg = pa_strerror
            .as_ref()
            .map(|f| unsafe { CStr::from_ptr(f(error)) }.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("PulseAudio error code {error}"));
        return Err(format!("Failed to open audio stream: {msg}"));
    }

    let _ = init_tx.send(Ok(()));

    let mut dsp = DspEngine::new(SAMPLE_RATE as f32);
    let mut buffer = [0.0_f32; FRAMES_PER_CHUNK * CHANNELS as usize];
    let byte_len = std::mem::size_of_val(&buffer);

    while !stop.load(Ordering::Relaxed) {
        dsp.process(&mut buffer, &params);
        let res = unsafe {
            pa_simple_write(
                stream,
                buffer.as_ptr() as *const c_void,
                byte_len,
                &mut error,
            )
        };
        if res < 0 {
            break;
        }
    }

    unsafe {
        pa_simple_free(stream);
    }

    Ok(())
}

/// Captures room audio from the default input (e.g. laptop mic) and updates
/// adaptive masking levels lock-free. Only active when Adaptive Mode is enabled.
pub struct MicMonitor {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl MicMonitor {
    pub fn start(params: Arc<AudioParams>) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);

        let handle = thread::Builder::new()
            .name("noised-mic".to_string())
            .spawn(move || {
                if let Err(e) = run_mic_loop(params, stop_thread, tx.clone()) {
                    let _ = tx.send(Err(e));
                }
            })
            .map_err(|e| format!("Failed to spawn mic thread: {e}"))?;

        match rx.recv() {
            Ok(Ok(())) => Ok(Self {
                stop,
                handle: Some(handle),
            }),
            Ok(Err(e)) => {
                let _ = handle.join();
                Err(e)
            }
            Err(_) => {
                let _ = handle.join();
                Err("Mic monitor thread terminated unexpectedly".to_string())
            }
        }
    }
}

impl Drop for MicMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn run_mic_loop(
    params: Arc<AudioParams>,
    stop: Arc<AtomicBool>,
    init_tx: std::sync::mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let lib_simple = unsafe { Library::new("libpulse-simple.so.0") }
        .map_err(|e| format!("Failed to load libpulse-simple.so.0: {e}"))?;
    let lib_pulse = unsafe { Library::new("libpulse.so.0") }.ok();

    let pa_simple_new: Symbol<PaSimpleNewFn> = unsafe { lib_simple.get(b"pa_simple_new\0") }
        .map_err(|e| format!("Missing pa_simple_new: {e}"))?;
    let pa_simple_read: Symbol<PaSimpleReadFn> = unsafe { lib_simple.get(b"pa_simple_read\0") }
        .map_err(|e| format!("Missing pa_simple_read: {e}"))?;
    let pa_simple_free: Symbol<PaSimpleFreeFn> = unsafe { lib_simple.get(b"pa_simple_free\0") }
        .map_err(|e| format!("Missing pa_simple_free: {e}"))?;
    let pa_strerror: Option<Symbol<PaStrerrorFn>> = lib_pulse
        .as_ref()
        .and_then(|l| unsafe { l.get(b"pa_strerror\0") }.ok());

    let app_name = CString::new("Noised").unwrap();
    let stream_name = CString::new("Environment Monitor").unwrap();

    let ss = PaSampleSpec {
        format: PA_SAMPLE_FLOAT32LE,
        rate: MIC_SAMPLE_RATE,
        channels: 1,
    };

    let attr = PaBufferAttr {
        maxlength: u32::MAX,
        tlength: u32::MAX,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: (MIC_CHUNK * std::mem::size_of::<f32>()) as u32,
    };

    let mut error: c_int = 0;
    let stream = unsafe {
        pa_simple_new(
            std::ptr::null(),
            app_name.as_ptr(),
            PA_STREAM_RECORD,
            std::ptr::null(),
            stream_name.as_ptr(),
            &ss,
            std::ptr::null(),
            &attr,
            &mut error,
        )
    };

    if stream.is_null() {
        let msg = pa_strerror
            .as_ref()
            .map(|f| unsafe { CStr::from_ptr(f(error)) }.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("PulseAudio error code {error}"));
        return Err(format!("Failed to open mic stream: {msg}"));
    }

    let _ = init_tx.send(Ok(()));

    // Simple 1.1 kHz bandpass biquad (Q=0.75) at 16 kHz to detect speech-band energy
    let w0 = std::f32::consts::TAU * (1100.0 / MIC_SAMPLE_RATE as f32);
    let alpha = w0.sin() / (2.0 * 0.75);
    let inv_a0 = 1.0 / (1.0 + alpha);
    let b0 = alpha * inv_a0;
    let b2 = -alpha * inv_a0;
    let a1 = -2.0 * w0.cos() * inv_a0;
    let a2 = (1.0 - alpha) * inv_a0;
    let (mut z1, mut z2) = (0.0_f32, 0.0_f32);

    let mut buf = [0.0_f32; MIC_CHUNK];
    let byte_len = std::mem::size_of_val(&buf);
    let mut env_broad = 0.0_f32;
    let mut env_speech = 0.0_f32;

    while !stop.load(Ordering::Relaxed) {
        let res = unsafe {
            pa_simple_read(
                stream,
                buf.as_mut_ptr() as *mut c_void,
                byte_len,
                &mut error,
            )
        };
        if res < 0 {
            break;
        }

        let mut sum_sq = 0.0_f32;
        let mut speech_sq = 0.0_f32;
        for &x in &buf {
            sum_sq += x * x;
            let y = b0 * x + z1;
            z1 = -a1 * y + z2;
            z2 = b2 * x - a2 * y;
            speech_sq += y * y;
        }

        let rms_broad = (sum_sq / MIC_CHUNK as f32).sqrt();
        let rms_speech = (speech_sq / MIC_CHUNK as f32).sqrt();

        // Map -55 dBFS (quiet room) .. -18 dBFS (loud room) -> 0.0 .. 1.0
        let db_broad = 20.0 * rms_broad.max(1e-6).log10();
        let db_speech = 20.0 * rms_speech.max(1e-6).log10();

        let norm_broad = ((db_broad + 55.0) / 37.0).clamp(0.0, 1.0);
        let norm_speech = ((db_speech + 58.0) / 36.0).clamp(0.0, 1.0);

        // Fast attack, gentle release
        let coeff_b = if norm_broad > env_broad { 0.25 } else { 0.04 };
        let coeff_s = if norm_speech > env_speech { 0.25 } else { 0.04 };
        env_broad += (norm_broad - env_broad) * coeff_b;
        env_speech += (norm_speech - env_speech) * coeff_s;

        params.set_adaptive_levels(env_broad, env_speech);
    }

    unsafe {
        pa_simple_free(stream);
    }

    Ok(())
}
