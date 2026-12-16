# noised

A low-overhead native Linux noise generator with real-time digital signal processing (DSP), a multi-band equalizer, and optional microphone-driven adaptive masking. Written in Rust using Iced.

## Repository structure

```text
noised/
├── .gitignore       # Git exclusion rules
├── Cargo.toml       # Package metadata, dependencies and release profile
├── Cargo.lock       # Locked dependency versions
├── README.md        # Project structure and architecture
└── src/
    ├── main.rs      # Application entry point, UI and state management
    ├── audio.rs     # PulseAudio playback and microphone capture
    ├── dsp.rs       # Noise synthesis, filters and audio processing
    ├── eq_canvas.rs # Interactive parametric equalizer visualization
    └── icons.rs     # Embedded SVG icons
```

## Source files

### [main.rs](src/main.rs) — Application and UI

Owns the Iced application lifecycle and user-facing controls.

- `main()`: configures and launches the desktop window.
- `NoisedApp`: holds UI state, shared audio parameters and audio worker handles.
- `Message`: represents user interactions such as playback, volume, pan, noise mode and EQ changes.
- `NoisedApp::boot()`: initializes application state.
- `NoisedApp::update()`: handles messages and updates audio parameters.
- `NoisedApp::view()`: constructs the interface.
- `sync_band()`: synchronizes EQ band settings with the audio engine.

### [audio.rs](src/audio.rs) — Audio backend

Connects the DSP engine to the Linux audio system using dynamically loaded PulseAudio C functions via `libloading`.

- `AudioOutput::start()` and `run_audio_loop()`: manage the playback worker and write generated audio to the output stream.
- `MicMonitor::start()` and `run_mic_loop()`: manage microphone capture for adaptive masking.
- Worker handles implement `Drop` for lifecycle cleanup.
- Playback uses 48 kHz stereo audio with 512-frame chunks; microphone capture uses 16 kHz.

### [dsp.rs](src/dsp.rs) — Signal processing

Contains the core audio algorithms, independent of the UI.

- `NoiseMode`: brown, pink, white and blocker modes.
- `AudioParams`: shared atomic controls for playback, volume, pan, preamp, EQ and polyrhythm settings.
- `BandConfig`, `FilterType`, `BiquadCoeffs`: parametric filter configuration and frequency response.
- `Xoshiro256pp`: pseudorandom sample generation.
- `ChannelState`: per-channel noise generation state.
- `DspEngine::process()`: fills output buffers with processed audio.
- Supports up to 12 EQ bands, with six as the default.
- Includes unit tests for noise generation, silence, EQ, pan and polyrhythm behavior.

### [eq_canvas.rs](src/eq_canvas.rs) — Equalizer canvas

Implements the interactive Iced canvas for visualizing and editing the parametric EQ.

- `EqCanvas`: renders the frequency response and band handles.
- `EqCanvasEvent`: reports band selection, dragging, Q adjustment and bypass toggles.
- `freq_to_norm()` and `norm_to_freq()`: convert between frequency and logarithmic graph coordinates.
- Uses DSP filter coefficients to calculate the displayed response.

### [icons.rs](src/icons.rs) — UI assets

Stores SVG icons directly as byte constants and exposes `handle()` to convert them into Iced SVG handles. No separate icon asset directory is required.

## Architecture

```mermaid
flowchart TD
    User --> UI["main.rs: Iced UI"]
    UI --> Params["dsp.rs: AudioParams"]
    UI --> EQ["eq_canvas.rs: EQ canvas"]
    EQ --> UI
    UI --> Icons["icons.rs: SVG assets"]
    Params --> DSP["dsp.rs: DspEngine"]
    DSP --> Audio["audio.rs: playback worker"]
    Audio --> Output["PulseAudio output"]
    Mic["Microphone"] --> Monitor["audio.rs: MicMonitor"]
    Monitor --> Params
```

The UI updates shared atomic parameters rather than generating audio itself. The playback worker runs the DSP engine and sends its output to PulseAudio. When adaptive masking is enabled, the microphone worker supplies adaptive levels through the shared parameters.

## Where to make changes

| Change | Start here |
| --- | --- |
| UI layout, controls or theme | `src/main.rs` |
| New noise algorithm or audio effect | `src/dsp.rs` |
| Audio device or stream handling | `src/audio.rs` |
| EQ graph or mouse interactions | `src/eq_canvas.rs` |
| Icons | `src/icons.rs` |
| Dependencies or build configuration | `Cargo.toml` |

## Build and run

Use a Rust toolchain supporting edition 2024, Cargo, and a Linux desktop environment with the PulseAudio-compatible runtime libraries available.

```bash
cargo run
cargo run --release
cargo test
```

The release profile enables thin LTO, a single codegen unit, symbol stripping and optimization level 3.

## Suggested reading order

1. `main.rs` — understand application state and messages.
2. `dsp.rs` — understand shared parameters and signal processing.
3. `audio.rs` — understand audio worker threads and system integration.
4. `eq_canvas.rs` — understand EQ rendering and interaction.
5. `icons.rs` — understand embedded visual assets.
