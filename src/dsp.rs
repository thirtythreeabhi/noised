use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

pub const MAX_EQ_BANDS: usize = 12;
pub const DEFAULT_BANDS: usize = 6;
pub const MIN_FREQ_HZ: f32 = 20.0;
pub const MAX_FREQ_HZ: f32 = 20_000.0;
pub const MIN_GAIN_DB: f32 = -18.0;
pub const MAX_GAIN_DB: f32 = 18.0;
pub const MIN_Q: f32 = 0.3;
pub const MAX_Q: f32 = 10.0;
pub const MIN_POLY_BPM: f32 = 24.0;
pub const MAX_POLY_BPM: f32 = 140.0;
pub const DEFAULT_POLY_BPM: f32 = 60.0;
pub const DEFAULT_POLY_DEPTH: f32 = 0.55;

pub const DEFAULT_FREQS: [f32; MAX_EQ_BANDS] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 12000.0, 16000.0, 18000.0,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NoiseMode {
    Brown = 0,
    Pink = 1,
    White = 2,
    Blocker = 3,
}

impl NoiseMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Brown,
            1 => Self::Pink,
            2 => Self::White,
            3 => Self::Blocker,
            _ => Self::Brown,
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Brown => "Brown Noise — Deep, warm low-frequency rumble",
            Self::Pink => "Pink Noise — Balanced -3 dB/oct natural spectrum",
            Self::White => "White Noise — Flat, crisp full-spectrum masking",
            Self::Blocker => "Noise Blocker — Adaptive speech & room-noise curtain",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PolyRatio {
    ThreeFour = 0,
    ThreeTwo = 1,
    FourFive = 2,
    FiveThree = 3,
    SevenFour = 4,
}

impl PolyRatio {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::ThreeFour,
            1 => Self::ThreeTwo,
            2 => Self::FourFive,
            3 => Self::FiveThree,
            4 => Self::SevenFour,
            _ => Self::ThreeFour,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::ThreeFour => Self::ThreeTwo,
            Self::ThreeTwo => Self::FourFive,
            Self::FourFive => Self::FiveThree,
            Self::FiveThree => Self::SevenFour,
            Self::SevenFour => Self::ThreeFour,
        }
    }

    pub fn beats(self) -> (f32, f32) {
        match self {
            Self::ThreeFour => (3.0, 4.0),
            Self::ThreeTwo => (3.0, 2.0),
            Self::FourFive => (4.0, 5.0),
            Self::FiveThree => (5.0, 3.0),
            Self::SevenFour => (7.0, 4.0),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ThreeFour => "3:4",
            Self::ThreeTwo => "3:2",
            Self::FourFive => "4:5",
            Self::FiveThree => "5:3",
            Self::SevenFour => "7:4",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::ThreeFour => "3:4 — Classic hypnotic cross-swell",
            Self::ThreeTwo => "3:2 — Gentle, grounded hemiola",
            Self::FourFive => "4:5 — Flowing, intricate drift",
            Self::FiveThree => "5:3 — Evolving meditative pulse",
            Self::SevenFour => "7:4 — Wide atmospheric cycle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FilterType {
    Peaking = 0,
    LowShelf = 1,
    HighShelf = 2,
    HighPass = 3,
    LowPass = 4,
}

impl FilterType {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Peaking,
            1 => Self::LowShelf,
            2 => Self::HighShelf,
            3 => Self::HighPass,
            4 => Self::LowPass,
            _ => Self::Peaking,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Peaking => Self::LowShelf,
            Self::LowShelf => Self::HighShelf,
            Self::HighShelf => Self::HighPass,
            Self::HighPass => Self::LowPass,
            Self::LowPass => Self::Peaking,
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Peaking => "Bell / Peaking — Boost or cut around frequency",
            Self::LowShelf => "Low Shelf — Boost or cut all frequencies below",
            Self::HighShelf => "High Shelf — Boost or cut all frequencies above",
            Self::HighPass => "High-Pass (Low Cut) — Attenuate frequencies below",
            Self::LowPass => "Low-Pass (High Cut) — Attenuate frequencies above",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Peaking => "Peak",
            Self::LowShelf => "L-Shelf",
            Self::HighShelf => "H-Shelf",
            Self::HighPass => "HPF",
            Self::LowPass => "LPF",
        }
    }

    pub fn uses_gain(self) -> bool {
        !matches!(self, Self::HighPass | Self::LowPass)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BandConfig {
    pub enabled: bool,
    pub filter_type: FilterType,
    pub freq_hz: f32,
    pub gain_db: f32,
    pub q: f32,
}

impl BandConfig {
    pub fn default_for(index: usize) -> Self {
        let filter_type = if index == 0 {
            FilterType::LowShelf
        } else {
            FilterType::Peaking
        };
        Self {
            enabled: true,
            filter_type,
            freq_hz: DEFAULT_FREQS[index.min(MAX_EQ_BANDS - 1)],
            gain_db: 0.0,
            q: 1.0,
        }
    }
}

/// Lock-free atomic storage for a single parametric EQ band.
struct AtomicBandParams {
    enabled: AtomicBool,
    filter_type: AtomicU8,
    freq_hz: AtomicU32,
    gain_db: AtomicU32,
    q: AtomicU32,
}

impl AtomicBandParams {
    fn new(cfg: BandConfig) -> Self {
        Self {
            enabled: AtomicBool::new(cfg.enabled),
            filter_type: AtomicU8::new(cfg.filter_type as u8),
            freq_hz: AtomicU32::new(cfg.freq_hz.to_bits()),
            gain_db: AtomicU32::new(cfg.gain_db.to_bits()),
            q: AtomicU32::new(cfg.q.to_bits()),
        }
    }

    fn load(&self) -> BandConfig {
        BandConfig {
            enabled: self.enabled.load(Ordering::Relaxed),
            filter_type: FilterType::from_u8(self.filter_type.load(Ordering::Relaxed)),
            freq_hz: f32::from_bits(self.freq_hz.load(Ordering::Relaxed)),
            gain_db: f32::from_bits(self.gain_db.load(Ordering::Relaxed)),
            q: f32::from_bits(self.q.load(Ordering::Relaxed)),
        }
    }

    fn store(&self, cfg: BandConfig) {
        self.enabled.store(cfg.enabled, Ordering::Relaxed);
        self.filter_type
            .store(cfg.filter_type as u8, Ordering::Relaxed);
        self.freq_hz.store(
            cfg.freq_hz.clamp(MIN_FREQ_HZ, MAX_FREQ_HZ).to_bits(),
            Ordering::Relaxed,
        );
        self.gain_db.store(
            cfg.gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB).to_bits(),
            Ordering::Relaxed,
        );
        self.q
            .store(cfg.q.clamp(MIN_Q, MAX_Q).to_bits(), Ordering::Relaxed);
    }
}

/// Lock-free parameter bridge between the UI thread and the real-time audio thread.
pub struct AudioParams {
    mode: AtomicU8,
    playing: AtomicBool,
    adaptive_enabled: AtomicBool,
    adaptive_boost: AtomicU32,
    adaptive_speech: AtomicU32,
    volume: AtomicU32,
    pan: AtomicU32,
    preamp_db: AtomicU32,
    active_bands: AtomicU8,
    bands: [AtomicBandParams; MAX_EQ_BANDS],
    poly_enabled: AtomicBool,
    poly_ratio: AtomicU8,
    poly_bpm: AtomicU32,
    poly_depth: AtomicU32,
}

impl AudioParams {
    pub fn new() -> Self {
        Self {
            mode: AtomicU8::new(NoiseMode::Brown as u8),
            playing: AtomicBool::new(true),
            adaptive_enabled: AtomicBool::new(false),
            adaptive_boost: AtomicU32::new(0.0_f32.to_bits()),
            adaptive_speech: AtomicU32::new(0.0_f32.to_bits()),
            volume: AtomicU32::new(0.45_f32.to_bits()),
            pan: AtomicU32::new(0.0_f32.to_bits()),
            preamp_db: AtomicU32::new(0.0_f32.to_bits()),
            active_bands: AtomicU8::new(DEFAULT_BANDS as u8),
            bands: std::array::from_fn(|i| AtomicBandParams::new(BandConfig::default_for(i))),
            poly_enabled: AtomicBool::new(false),
            poly_ratio: AtomicU8::new(PolyRatio::ThreeFour as u8),
            poly_bpm: AtomicU32::new(DEFAULT_POLY_BPM.to_bits()),
            poly_depth: AtomicU32::new(DEFAULT_POLY_DEPTH.to_bits()),
        }
    }

    pub fn set_adaptive_enabled(&self, enabled: bool) {
        self.adaptive_enabled.store(enabled, Ordering::Relaxed);
        if !enabled {
            self.adaptive_boost.store(0.0_f32.to_bits(), Ordering::Relaxed);
            self.adaptive_speech.store(0.0_f32.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn adaptive_enabled(&self) -> bool {
        self.adaptive_enabled.load(Ordering::Relaxed)
    }

    pub fn set_adaptive_levels(&self, boost: f32, speech: f32) {
        self.adaptive_boost
            .store(boost.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.adaptive_speech
            .store(speech.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn adaptive_boost(&self) -> f32 {
        f32::from_bits(self.adaptive_boost.load(Ordering::Relaxed))
    }

    pub fn adaptive_speech(&self) -> f32 {
        f32::from_bits(self.adaptive_speech.load(Ordering::Relaxed))
    }

    pub fn set_mode(&self, mode: NoiseMode) {
        self.mode.store(mode as u8, Ordering::Relaxed);
    }

    pub fn mode(&self) -> NoiseMode {
        NoiseMode::from_u8(self.mode.load(Ordering::Relaxed))
    }

    pub fn set_playing(&self, playing: bool) {
        self.playing.store(playing, Ordering::Relaxed);
    }

    pub fn is_playing(&self) -> bool {
        self.playing.load(Ordering::Relaxed)
    }

    pub fn set_volume(&self, vol: f32) {
        self.volume
            .store(vol.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Ordering::Relaxed))
    }

    pub fn set_pan(&self, pan: f32) {
        self.pan
            .store(pan.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn pan(&self) -> f32 {
        f32::from_bits(self.pan.load(Ordering::Relaxed))
    }

    pub fn set_preamp_db(&self, db: f32) {
        self.preamp_db
            .store(db.clamp(-12.0, 12.0).to_bits(), Ordering::Relaxed);
    }

    pub fn preamp_db(&self) -> f32 {
        f32::from_bits(self.preamp_db.load(Ordering::Relaxed))
    }

    pub fn set_active_bands(&self, count: usize) {
        self.active_bands
            .store(count.clamp(1, MAX_EQ_BANDS) as u8, Ordering::Relaxed);
    }

    pub fn active_bands(&self) -> usize {
        (self.active_bands.load(Ordering::Relaxed) as usize).clamp(1, MAX_EQ_BANDS)
    }

    pub fn set_band(&self, index: usize, cfg: BandConfig) {
        if index < MAX_EQ_BANDS {
            self.bands[index].store(cfg);
        }
    }

    pub fn band(&self, index: usize) -> BandConfig {
        if index < MAX_EQ_BANDS {
            self.bands[index].load()
        } else {
            BandConfig::default_for(0)
        }
    }

    pub fn set_poly_enabled(&self, enabled: bool) {
        self.poly_enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn poly_enabled(&self) -> bool {
        self.poly_enabled.load(Ordering::Relaxed)
    }

    pub fn set_poly_ratio(&self, ratio: PolyRatio) {
        self.poly_ratio.store(ratio as u8, Ordering::Relaxed);
    }

    pub fn poly_ratio(&self) -> PolyRatio {
        PolyRatio::from_u8(self.poly_ratio.load(Ordering::Relaxed))
    }

    pub fn set_poly_bpm(&self, bpm: f32) {
        self.poly_bpm.store(
            bpm.clamp(MIN_POLY_BPM, MAX_POLY_BPM).to_bits(),
            Ordering::Relaxed,
        );
    }

    pub fn poly_bpm(&self) -> f32 {
        f32::from_bits(self.poly_bpm.load(Ordering::Relaxed))
    }

    pub fn set_poly_depth(&self, depth: f32) {
        self.poly_depth
            .store(depth.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn poly_depth(&self) -> f32 {
        f32::from_bits(self.poly_depth.load(Ordering::Relaxed))
    }
}

/// Normalized biquad coefficients (a0 = 1.0).
#[derive(Clone, Copy, Debug)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

impl BiquadCoeffs {
    pub const IDENTITY: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    pub fn from_band(sample_rate: f32, cfg: BandConfig) -> Self {
        if !cfg.enabled {
            return Self::IDENTITY;
        }
        let freq = cfg.freq_hz.clamp(MIN_FREQ_HZ, (sample_rate * 0.48).min(MAX_FREQ_HZ));
        let q = cfg.q.clamp(MIN_Q, MAX_Q);
        let gain_db = cfg.gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB);

        if cfg.filter_type.uses_gain() && gain_db.abs() < 0.01 {
            return Self::IDENTITY;
        }

        let w0 = TAU * (freq / sample_rate).clamp(0.0001, 0.49);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();

        let (b0, b1, b2, a0, a1, a2) = match cfg.filter_type {
            FilterType::Peaking => {
                let a = 10.0_f32.powf(gain_db / 40.0);
                let alpha = sin_w0 / (2.0 * q);
                (
                    1.0 + alpha * a,
                    -2.0 * cos_w0,
                    1.0 - alpha * a,
                    1.0 + alpha / a,
                    -2.0 * cos_w0,
                    1.0 - alpha / a,
                )
            }
            FilterType::LowShelf => {
                let a = 10.0_f32.powf(gain_db / 40.0);
                // Convert Q to shelf slope S (clamped safely)
                let alpha = sin_w0 / (2.0 * q.clamp(0.3, 2.0));
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                    (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            FilterType::HighShelf => {
                let a = 10.0_f32.powf(gain_db / 40.0);
                let alpha = sin_w0 / (2.0 * q.clamp(0.3, 2.0));
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                    (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            FilterType::HighPass => {
                let alpha = sin_w0 / (2.0 * q);
                (
                    (1.0 + cos_w0) * 0.5,
                    -(1.0 + cos_w0),
                    (1.0 + cos_w0) * 0.5,
                    1.0 + alpha,
                    -2.0 * cos_w0,
                    1.0 - alpha,
                )
            }
            FilterType::LowPass => {
                let alpha = sin_w0 / (2.0 * q);
                (
                    (1.0 - cos_w0) * 0.5,
                    1.0 - cos_w0,
                    (1.0 - cos_w0) * 0.5,
                    1.0 + alpha,
                    -2.0 * cos_w0,
                    1.0 - alpha,
                )
            }
        };

        let inv_a0 = 1.0 / a0;
        Self {
            b0: b0 * inv_a0,
            b1: b1 * inv_a0,
            b2: b2 * inv_a0,
            a1: a1 * inv_a0,
            a2: a2 * inv_a0,
        }
    }

    /// Exact magnitude response in dB at `freq_hz` for plotting the EQ curve.
    pub fn magnitude_db(self, freq_hz: f32, sample_rate: f32) -> f32 {
        let w = (TAU * freq_hz / sample_rate) as f64;
        let cos_w = w.cos();
        let cos_2w = (2.0 * w).cos();

        let b0 = self.b0 as f64;
        let b1 = self.b1 as f64;
        let b2 = self.b2 as f64;
        let a1 = self.a1 as f64;
        let a2 = self.a2 as f64;

        let num = b0 * b0 + b1 * b1 + b2 * b2 + 2.0 * (b0 * b1 + b1 * b2) * cos_w + 2.0 * b0 * b2 * cos_2w;
        let den = 1.0 + a1 * a1 + a2 * a2 + 2.0 * (a1 + a1 * a2) * cos_w + 2.0 * a2 * cos_2w;

        let mag_sq = (num / den.max(1e-18)).max(1e-12);
        10.0 * (mag_sq as f32).log10()
    }
}

/// Fast xoshiro256++ PRNG for real-time audio synthesis (no allocations, no syscalls).
struct Xoshiro256pp {
    s: [u64; 4],
}

impl Xoshiro256pp {
    fn new(seed: u64) -> Self {
        let mut x = seed;
        let mut splitmix = || {
            x = x.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        };
        Self {
            s: [splitmix(), splitmix(), splitmix(), splitmix()],
        }
    }

    #[inline(always)]
    fn next_u64(&mut self) -> u64 {
        let result = self.s[0]
            .wrapping_add(self.s[3])
            .rotate_left(23)
            .wrapping_add(self.s[0]);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Returns a uniform f32 in [-1.0, 1.0].
    #[inline(always)]
    fn next_bipolar(&mut self) -> f32 {
        let u = (self.next_u64() >> 40) as f32 * (1.0 / 16777216.0);
        u * 2.0 - 1.0
    }
}

#[derive(Clone, Copy)]
struct Biquad {
    c: BiquadCoeffs,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            c: BiquadCoeffs::IDENTITY,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline(always)]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.c.b0 * x + self.z1;
        self.z1 = self.c.b1 * x - self.c.a1 * y + self.z2;
        self.z2 = self.c.b2 * x - self.c.a2 * y;
        y
    }

    fn set_bandpass(&mut self, sample_rate: f32, freq: f32, q: f32) {
        let w0 = TAU * (freq / sample_rate).clamp(0.0001, 0.49);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let inv_a0 = 1.0 / (1.0 + alpha);
        self.c = BiquadCoeffs {
            b0: alpha * inv_a0,
            b1: 0.0,
            b2: -alpha * inv_a0,
            a1: -2.0 * cos_w0 * inv_a0,
            a2: (1.0 - alpha) * inv_a0,
        };
    }
}

struct ChannelState {
    rng: Xoshiro256pp,
    pink_b: [f32; 7],
    brown_state: f32,
    dc_x1: f32,
    dc_y1: f32,
    blocker_bp: Biquad,
    eq: [Biquad; MAX_EQ_BANDS],
}

impl ChannelState {
    fn new(seed: u64, sample_rate: f32) -> Self {
        let mut blocker_bp = Biquad::identity();
        blocker_bp.set_bandpass(sample_rate, 1100.0, 0.75);
        Self {
            rng: Xoshiro256pp::new(seed),
            pink_b: [0.0; 7],
            brown_state: 0.0,
            dc_x1: 0.0,
            dc_y1: 0.0,
            blocker_bp,
            eq: [Biquad::identity(); MAX_EQ_BANDS],
        }
    }

    #[inline(always)]
    fn next_pink(&mut self, white: f32) -> f32 {
        let b = &mut self.pink_b;
        b[0] = 0.99886 * b[0] + white * 0.0555179;
        b[1] = 0.99332 * b[1] + white * 0.0750759;
        b[2] = 0.96900 * b[2] + white * 0.1538520;
        b[3] = 0.86650 * b[3] + white * 0.3104856;
        b[4] = 0.55000 * b[4] + white * 0.5329522;
        b[5] = -0.7616 * b[5] - white * 0.0168980;
        let pink = b[0] + b[1] + b[2] + b[3] + b[4] + b[5] + b[6] + white * 0.5362;
        b[6] = white * 0.115926;
        pink * 0.11
    }

    #[inline(always)]
    fn next_brown(&mut self, white: f32, leak_coeff: f32) -> f32 {
        self.brown_state = (self.brown_state + leak_coeff * white) / (1.0 + leak_coeff);
        let x = self.brown_state * 3.1;
        let y = x - self.dc_x1 + 0.997 * self.dc_y1;
        self.dc_x1 = x;
        self.dc_y1 = y;
        y
    }
}

/// Real-time stereo noise + selectable-band parametric equalizer DSP engine.
/// Zero heap allocations after construction.
pub struct DspEngine {
    sample_rate: f32,
    channels: [ChannelState; 2],
    smooth_volume: f32,
    smooth_pan: f32,
    smooth_preamp: f32,
    smooth_adaptive_boost: f32,
    smooth_adaptive_speech: f32,
    smooth_bands: [BandConfig; MAX_EQ_BANDS],
    active_bands: usize,
    active_mode: NoiseMode,
    mode_fade: f32,
    lfo_phase_a: f32,
    lfo_phase_b: f32,
    poly_phase_a: f32,
    poly_phase_b: f32,
    smooth_poly_depth: f32,
    control_counter: u32,
}

impl DspEngine {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            sample_rate: sr,
            channels: [
                ChannelState::new(0x9e37_79b9_7f4a_7c15, sr),
                ChannelState::new(0xbf58_476d_1ce4_e5b9, sr),
            ],
            smooth_volume: 0.0,
            smooth_pan: 0.0,
            smooth_preamp: 1.0,
            smooth_adaptive_boost: 0.0,
            smooth_adaptive_speech: 0.0,
            smooth_bands: std::array::from_fn(BandConfig::default_for),
            active_bands: DEFAULT_BANDS,
            active_mode: NoiseMode::Brown,
            mode_fade: 1.0,
            lfo_phase_a: 0.0,
            lfo_phase_b: 0.25,
            poly_phase_a: 0.0,
            poly_phase_b: 0.0,
            smooth_poly_depth: 0.0,
            control_counter: 0,
        }
    }

    fn update_eq_coeffs(&mut self, params: &AudioParams) {
        self.active_bands = params.active_bands();

        for i in 0..self.active_bands {
            let target = params.band(i);
            let cur = &mut self.smooth_bands[i];

            let mut changed =
                cur.enabled != target.enabled || cur.filter_type != target.filter_type;
            cur.enabled = target.enabled;
            cur.filter_type = target.filter_type;

            if (target.freq_hz - cur.freq_hz).abs() > 0.2 {
                cur.freq_hz += (target.freq_hz - cur.freq_hz) * 0.3;
                changed = true;
            } else if cur.freq_hz != target.freq_hz {
                cur.freq_hz = target.freq_hz;
                changed = true;
            }

            if (target.gain_db - cur.gain_db).abs() > 0.005 {
                cur.gain_db += (target.gain_db - cur.gain_db) * 0.3;
                changed = true;
            } else if cur.gain_db != target.gain_db {
                cur.gain_db = target.gain_db;
                changed = true;
            }

            if (target.q - cur.q).abs() > 0.002 {
                cur.q += (target.q - cur.q) * 0.3;
                changed = true;
            } else if cur.q != target.q {
                cur.q = target.q;
                changed = true;
            }

            if changed {
                let coeffs = BiquadCoeffs::from_band(self.sample_rate, *cur);
                self.channels[0].eq[i].c = coeffs;
                self.channels[1].eq[i].c = coeffs;
            }
        }
    }

    /// Fill an interleaved stereo f32 output buffer (`[L, R, L, R, ...]`).
    pub fn process(&mut self, out: &mut [f32], params: &AudioParams) {
        let target_mode = params.mode();
        if target_mode != self.active_mode {
            self.active_mode = target_mode;
            self.mode_fade = 0.0;
        }

        let (target_boost, target_speech) = if params.adaptive_enabled() {
            (params.adaptive_boost(), params.adaptive_speech())
        } else {
            (0.0, 0.0)
        };
        let target_vol = if params.is_playing() {
            let base = params.volume();
            let adapted = (base * (1.0 + 0.55 * self.smooth_adaptive_boost)).min(1.0);
            adapted * adapted
        } else {
            0.0
        };
        let target_pan = params.pan();
        let target_preamp = 10.0_f32.powf(params.preamp_db() / 20.0);
        let target_poly_depth = if params.poly_enabled() {
            params.poly_depth()
        } else {
            0.0
        };
        let (beats_a, beats_b) = params.poly_ratio().beats();
        let cycle_hz = params.poly_bpm() / 240.0;
        let poly_inc_a = (cycle_hz * beats_a) / self.sample_rate;
        let poly_inc_b = (cycle_hz * beats_b) / self.sample_rate;

        let vol_smooth = 1.0 - (-1.0 / (0.015 * self.sample_rate)).exp();
        let adaptive_smooth = 1.0 - (-1.0 / (1.2 * self.sample_rate)).exp();
        let fade_step = 1.0 / (0.020 * self.sample_rate);
        let brown_leak = 0.02 * (48000.0 / self.sample_rate);
        let lfo_inc_a = 0.07 / self.sample_rate;
        let lfo_inc_b = 0.11 / self.sample_rate;

        for frame in out.chunks_exact_mut(2) {
            if self.control_counter == 0 {
                self.update_eq_coeffs(params);
            }
            self.control_counter = (self.control_counter + 1) & 31;

            self.smooth_adaptive_boost +=
                (target_boost - self.smooth_adaptive_boost) * adaptive_smooth;
            self.smooth_adaptive_speech +=
                (target_speech - self.smooth_adaptive_speech) * adaptive_smooth;
            self.smooth_volume += (target_vol - self.smooth_volume) * vol_smooth;
            self.smooth_pan += (target_pan - self.smooth_pan) * vol_smooth;
            self.smooth_preamp += (target_preamp - self.smooth_preamp) * vol_smooth;
            self.smooth_poly_depth += (target_poly_depth - self.smooth_poly_depth) * vol_smooth;
            if self.mode_fade < 1.0 {
                self.mode_fade = (self.mode_fade + fade_step).min(1.0);
            }

            if self.smooth_volume < 1e-6 && target_vol == 0.0 {
                frame[0] = 0.0;
                frame[1] = 0.0;
                continue;
            }

            self.lfo_phase_a += lfo_inc_a;
            if self.lfo_phase_a >= 1.0 {
                self.lfo_phase_a -= 1.0;
            }
            self.lfo_phase_b += lfo_inc_b;
            if self.lfo_phase_b >= 1.0 {
                self.lfo_phase_b -= 1.0;
            }
            let lfo_mod = 1.0
                + 0.06 * (self.lfo_phase_a * TAU).sin()
                + 0.04 * (self.lfo_phase_b * TAU).sin();

            let (env_a, env_b) = if self.smooth_poly_depth > 1e-5 {
                self.poly_phase_a = (self.poly_phase_a + poly_inc_a).fract();
                self.poly_phase_b = (self.poly_phase_b + poly_inc_b).fract();
                let a = ((1.0 - (self.poly_phase_a * TAU).cos()) * 0.5).powf(1.5);
                let b = ((1.0 - (self.poly_phase_b * TAU).cos()) * 0.5).powf(1.5);
                (a, b)
            } else {
                (0.0, 0.0)
            };

            let gain = self.smooth_volume * self.mode_fade;
            let pan = self.smooth_pan.clamp(-1.0, 1.0);
            let pan_gains = if pan >= 0.0 {
                [(pan * std::f32::consts::FRAC_PI_2).cos(), 1.0]
            } else {
                [1.0, (-pan * std::f32::consts::FRAC_PI_2).cos()]
            };
            let preamp = self.smooth_preamp;
            let poly_depth = self.smooth_poly_depth;
            let active_bands = self.active_bands;

            for (ch_idx, sample_out) in frame.iter_mut().enumerate() {
                let ch = &mut self.channels[ch_idx];
                let white = ch.rng.next_bipolar();

                let raw = match self.active_mode {
                    NoiseMode::White => white * 0.24,
                    NoiseMode::Pink => ch.next_pink(white) * 0.72,
                    NoiseMode::Brown => ch.next_brown(white, brown_leak) * 0.85,
                    NoiseMode::Blocker => {
                        let pink = ch.next_pink(white);
                        let brown = ch.next_brown(white, brown_leak);
                        let speech_mask = ch.blocker_bp.process(pink) * 0.95;
                        let speech_weight = 0.45 + 0.30 * self.smooth_adaptive_speech;
                        (pink * 0.45 + brown * 0.40 + speech_mask * speech_weight) * lfo_mod
                    }
                };

                let poly_mod = if poly_depth > 1e-5 {
                    let ch_env = if ch_idx == 0 {
                        0.70 * env_a + 0.30 * env_b
                    } else {
                        0.30 * env_a + 0.70 * env_b
                    };
                    1.0 - 0.55 * poly_depth + 0.55 * poly_depth * ch_env
                } else {
                    1.0
                };

                let mut eq_out = raw * poly_mod * preamp;
                for band in 0..active_bands {
                    if self.smooth_bands[band].enabled {
                        eq_out = ch.eq[band].process(eq_out);
                    }
                }

                *sample_out = (eq_out * gain * pan_gains[ch_idx] * 0.95).tanh();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsp_generates_non_zero_audio_for_all_modes() {
        let params = AudioParams::new();
        params.set_volume(0.8);
        params.set_playing(true);

        for mode in [
            NoiseMode::Brown,
            NoiseMode::Pink,
            NoiseMode::White,
            NoiseMode::Blocker,
        ] {
            params.set_mode(mode);
            let mut engine = DspEngine::new(48000.0);
            let mut buf = vec![0.0_f32; 2048];
            engine.process(&mut buf, &params);
            let energy: f32 = buf.iter().map(|s| s * s).sum();
            assert!(energy > 0.01, "Mode {:?} produced near-zero energy", mode);
            assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
    }

    #[test]
    fn dsp_parametric_band_count_and_boost() {
        let params = AudioParams::new();
        params.set_mode(NoiseMode::White);
        params.set_volume(0.5);
        params.set_active_bands(10);

        let mut engine_flat = DspEngine::new(48000.0);
        let mut buf_flat = vec![0.0_f32; 4096];
        engine_flat.process(&mut buf_flat, &params);
        let energy_flat: f32 = buf_flat.iter().map(|s| s * s).sum();

        for b in 0..10 {
            let mut cfg = params.band(b);
            cfg.gain_db = 9.0;
            params.set_band(b, cfg);
        }
        let mut engine_boost = DspEngine::new(48000.0);
        let mut buf_boost = vec![0.0_f32; 4096];
        engine_boost.process(&mut buf_boost, &params);
        let energy_boost: f32 = buf_boost.iter().map(|s| s * s).sum();

        assert!(
            energy_boost > energy_flat * 1.5,
            "EQ boost did not increase energy: flat={energy_flat}, boost={energy_boost}"
        );
    }

    #[test]
    fn dsp_paused_produces_silence() {
        let params = AudioParams::new();
        params.set_playing(false);
        let mut engine = DspEngine::new(48000.0);
        let mut buf = vec![1.0_f32; 1024];
        engine.process(&mut buf, &params);
        assert!(buf.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn dsp_polyrhythm_modulates_stereo_and_stays_bounded() {
        let params = AudioParams::new();
        params.set_mode(NoiseMode::Pink);
        params.set_volume(0.7);
        params.set_playing(true);
        params.set_poly_enabled(true);
        params.set_poly_ratio(PolyRatio::ThreeFour);
        params.set_poly_bpm(120.0);
        params.set_poly_depth(1.0);

        let mut engine = DspEngine::new(48000.0);
        // Process 1 second (48,000 stereo frames)
        let mut buf = vec![0.0_f32; 48000 * 2];
        engine.process(&mut buf, &params);

        let energy_l: f32 = buf.iter().step_by(2).map(|s| s * s).sum();
        let energy_r: f32 = buf.iter().skip(1).step_by(2).map(|s| s * s).sum();
        assert!(energy_l > 1.0 && energy_r > 1.0);
        assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        assert!(engine.smooth_poly_depth > 0.99);
    }

    #[test]
    fn dsp_polyrhythm_disabled_keeps_depth_zero() {
        let params = AudioParams::new();
        params.set_poly_enabled(false);
        params.set_poly_depth(0.8);

        let mut engine = DspEngine::new(48000.0);
        let mut buf = vec![0.0_f32; 2048];
        engine.process(&mut buf, &params);
        assert_eq!(engine.smooth_poly_depth, 0.0);
    }

    #[test]
    fn dsp_pan_shifts_balance_right() {
        let params = AudioParams::new();
        params.set_mode(NoiseMode::White);
        params.set_volume(0.8);
        params.set_playing(true);
        params.set_pan(1.0);

        let mut engine = DspEngine::new(48000.0);
        // Settle smoothing, then check last block
        let mut buf = vec![0.0_f32; 8192];
        engine.process(&mut buf, &params);
        let tail = &buf[4096..];
        let energy_l: f32 = tail.iter().step_by(2).map(|s| s * s).sum();
        let energy_r: f32 = tail.iter().skip(1).step_by(2).map(|s| s * s).sum();
        assert!(energy_r > 1.0);
        assert!(energy_l < energy_r * 0.01);
    }
}
