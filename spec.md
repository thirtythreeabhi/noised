For maximum performance on Linux—minimal RAM, near-zero CPU usage, instant startup, and zero audio dropouts—build it with **Rust + native PipeWire (or `miniaudio`) + GTK4 (or a TUI with `ratatui`)**.

A noise generator runs in the background for hours. Performance here means two things: a **zero-allocation real-time audio thread** (so audio never crackles under system load) and an **event-driven UI** that drops to 0% CPU/GPU the moment you stop touching the sliders.

## Stack Comparison

| Stack | Idle RAM | Active CPU | Audio Backend | Best For |
| --- | --- | --- | --- | --- |
| **Rust + `pipewire-rs` (or `cpal`) + `gtk4-rs**` | 15–25 MB | Under 0.5% | PipeWire / ALSA | Native Wayland/X11 desktop app with system tray and zero idle GPU draw |
| **C++20 + `miniaudio` + `FLTK` or `Dear ImGui**` | 8–15 MB | Under 0.5% | Pulse/PipeWire, ALSA, JACK | Single static binary with minimal external dependencies |
| **Rust + `cpal` + `ratatui` (TUI)** | 2–5 MB | Under 0.3% | PipeWire / ALSA | Absolute bare-metal footprint; runs in a terminal or background daemon |
| **Avoid: Electron / Tauri / Python** | 80–300 MB | 1–5% | Web Audio / wrappers | Unnecessary browser engine or garbage-collector overhead for audio sliders |

## Why Each Layer Wins

* **Language — Rust over C++ (especially for AI generation):** Both compile to identical machine-code speed with no garbage collector. Rust wins when AI writes the codebase because the compiler enforces thread safety (`Send`/`Sync`) between the UI thread and the real-time audio callback at compile time, catching race conditions and use-after-free bugs that C++ silently compiles.
* **Audio Backend — PipeWire or `miniaudio`:** Modern Linux distros standardize on PipeWire. Talking to PipeWire directly (via `pipewire-rs` or the `pipewire-pulse` compatibility layer) lets the app show up cleanly in GNOME/KDE volume mixers and avoids exclusive ALSA device locking. If you go with C/C++, **`miniaudio`** is a single-header library that automatically negotiates PipeWire/PulseAudio, ALSA, and JACK at runtime with zero dependency headaches.
* **UI Toolkit — Retained-Mode Native:** **GTK4** (or **Qt6** / **Slint**) only repaints when a control changes, using 0% CPU/GPU while sitting open. If you choose an immediate-mode UI like `egui` or `Dear ImGui`, configure it for event-driven rendering (`wait_events`) rather than a 60 FPS loop, otherwise it will burn GPU cycles redrawing static sliders.

## Architecture Decisions That Matter Most for Performance

Even with a fast stack, three implementation choices determine whether the app feels truly lightweight:

1. **Synthesize math, don't loop WAV files:** Generate noise mathematically in real time instead of decoding audio samples from disk. A fast PRNG (`xoshiro256++` or `PCG32`) fed into lightweight IIR filters (Paul Kellet's filter for pink noise, a leaky integrator for brown noise, and biquad bandpass/lowpass filters modulated by slow LFOs for rain, wind, or fan hum) takes microseconds per audio buffer, uses virtually zero RAM, and never has audible loop seams.
2. **Keep the audio callback lock-free:** Never allocate memory, read files, or acquire a `Mutex` inside the audio callback. Pass slider values (volume, tone, filter cutoff) from the UI thread to the audio thread using atomic variables (`AtomicU32` storing `f32` bits) with simple sample-by-sample smoothing to prevent zipper noise when dragging sliders.
3. **Detach the audio engine from the window:** Run the DSP loop in a background thread (or a headless daemon) and allow closing the window to a system tray icon (`StatusNotifierItem` via `ksni` in Rust). Destroying or hiding the GUI surface drops graphics memory to near zero while audio keeps playing.

Do you want a native desktop GUI (like GTK4 with a system tray icon), or would you rather go ultra-minimal with a terminal UI and background daemon?

Desktop GUI- modern also. The agent may download and use libraries for good ui. not text heavy ui. icon first with test as tooltip.
