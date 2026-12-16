mod audio;
mod dsp;
mod eq_canvas;
mod icons;

use audio::{AudioOutput, MicMonitor};
use dsp::{
    AudioParams, BandConfig, DEFAULT_BANDS, DEFAULT_POLY_BPM, DEFAULT_POLY_DEPTH, FilterType,
    MAX_EQ_BANDS, MAX_GAIN_DB, MAX_POLY_BPM, MAX_Q, MIN_GAIN_DB, MIN_POLY_BPM, MIN_Q, NoiseMode,
    PolyRatio,
};
use eq_canvas::{EqCanvas, EqCanvasEvent, freq_to_norm, norm_to_freq};
use iced::widget::{
    button, canvas, column, container, row, slider, space, svg, text, tooltip, vertical_slider,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Theme, window};
use std::sync::Arc;

fn main() -> iced::Result {
    iced::application(NoisedApp::boot, NoisedApp::update, NoisedApp::view)
        .title("noised")
        .theme(NoisedApp::theme)
        .window(window::Settings {
            size: iced::Size::new(520.0, 640.0),
            resizable: false,
            ..Default::default()
        })
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EqView {
    Sliders,
    Parametric,
}

struct NoisedApp {
    params: Arc<AudioParams>,
    _audio: Option<AudioOutput>,
    mic_monitor: Option<MicMonitor>,
    audio_error: Option<String>,
    mode: NoiseMode,
    playing: bool,
    adaptive: bool,
    muted: bool,
    volume: f32,
    pan: f32,
    preamp_db: f32,
    poly_enabled: bool,
    poly_ratio: PolyRatio,
    poly_bpm: f32,
    poly_depth: f32,
    eq_view: EqView,
    active_bands: usize,
    selected_band: usize,
    bands: [BandConfig; MAX_EQ_BANDS],
}

#[derive(Debug, Clone)]
enum Message {
    SelectMode(NoiseMode),
    TogglePlay,
    ToggleAdaptive,
    ToggleMute,
    VolumeChanged(f32),
    PanChanged(f32),
    ResetPan,
    PreampChanged(f32),
    TogglePoly,
    CyclePolyRatio,
    PolyBpmChanged(f32),
    PolyDepthChanged(f32),
    ToggleEqView,
    SetBandCount(usize),
    SelectBand(usize),
    ToggleBandBypass(usize),
    CycleFilterType(usize),
    BandFreqNormChanged(usize, f32),
    BandGainChanged(usize, f32),
    BandQChanged(usize, f32),
    CanvasEvent(EqCanvasEvent),
    ResetEq,
}

impl NoisedApp {
    fn boot() -> Self {
        let params = Arc::new(AudioParams::new());
        let (audio, audio_error) = match AudioOutput::start(Arc::clone(&params)) {
            Ok(out) => (Some(out), None),
            Err(err) => (None, Some(err)),
        };

        Self {
            params,
            _audio: audio,
            mic_monitor: None,
            audio_error,
            mode: NoiseMode::Brown,
            playing: true,
            adaptive: false,
            muted: false,
            volume: 0.45,
            pan: 0.0,
            preamp_db: 0.0,
            poly_enabled: false,
            poly_ratio: PolyRatio::ThreeFour,
            poly_bpm: DEFAULT_POLY_BPM,
            poly_depth: DEFAULT_POLY_DEPTH,
            eq_view: EqView::Sliders,
            active_bands: DEFAULT_BANDS,
            selected_band: 0,
            bands: std::array::from_fn(BandConfig::default_for),
        }
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    fn sync_band(&self, index: usize) {
        if index < MAX_EQ_BANDS {
            self.params.set_band(index, self.bands[index]);
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::SelectMode(mode) => {
                self.mode = mode;
                self.params.set_mode(mode);
            }
            Message::TogglePlay => {
                self.playing = !self.playing;
                self.params.set_playing(self.playing);
            }
            Message::ToggleAdaptive => {
                if self.adaptive {
                    self.adaptive = false;
                    self.mic_monitor = None;
                    self.params.set_adaptive_enabled(false);
                } else {
                    match MicMonitor::start(Arc::clone(&self.params)) {
                        Ok(mon) => {
                            self.mic_monitor = Some(mon);
                            self.adaptive = true;
                            self.params.set_adaptive_enabled(true);
                            self.audio_error = None;
                        }
                        Err(err) => {
                            self.adaptive = false;
                            self.params.set_adaptive_enabled(false);
                            self.audio_error = Some(err);
                        }
                    }
                }
            }
            Message::ToggleMute => {
                self.muted = !self.muted;
                self.params
                    .set_volume(if self.muted { 0.0 } else { self.volume });
            }
            Message::VolumeChanged(vol) => {
                self.volume = vol;
                if self.muted && vol > 0.0 {
                    self.muted = false;
                }
                self.params.set_volume(if self.muted { 0.0 } else { vol });
            }
            Message::PanChanged(pan) => {
                // Snap lightly near center for easy zeroing
                let snapped = if pan.abs() < 0.03 { 0.0 } else { pan };
                self.pan = snapped;
                self.params.set_pan(snapped);
            }
            Message::ResetPan => {
                self.pan = 0.0;
                self.params.set_pan(0.0);
            }
            Message::PreampChanged(db) => {
                self.preamp_db = db;
                self.params.set_preamp_db(db);
            }
            Message::TogglePoly => {
                self.poly_enabled = !self.poly_enabled;
                self.params.set_poly_enabled(self.poly_enabled);
            }
            Message::CyclePolyRatio => {
                self.poly_ratio = self.poly_ratio.next();
                self.params.set_poly_ratio(self.poly_ratio);
            }
            Message::PolyBpmChanged(bpm) => {
                self.poly_bpm = bpm;
                self.params.set_poly_bpm(bpm);
            }
            Message::PolyDepthChanged(depth) => {
                self.poly_depth = depth;
                self.params.set_poly_depth(depth);
            }
            Message::ToggleEqView => {
                self.eq_view = match self.eq_view {
                    EqView::Sliders => EqView::Parametric,
                    EqView::Parametric => EqView::Sliders,
                };
            }
            Message::SetBandCount(count) => {
                let next = count.clamp(1, MAX_EQ_BANDS);
                self.active_bands = next;
                self.params.set_active_bands(next);
                if self.selected_band >= next {
                    self.selected_band = next - 1;
                }
            }
            Message::SelectBand(band) => {
                if band < self.active_bands {
                    self.selected_band = band;
                }
            }
            Message::ToggleBandBypass(band) => {
                if band < self.active_bands {
                    self.bands[band].enabled = !self.bands[band].enabled;
                    self.sync_band(band);
                }
            }
            Message::CycleFilterType(band) => {
                if band < self.active_bands {
                    self.bands[band].filter_type = self.bands[band].filter_type.next();
                    self.sync_band(band);
                }
            }
            Message::BandFreqNormChanged(band, norm) => {
                if band < self.active_bands {
                    self.bands[band].freq_hz = norm_to_freq(norm);
                    self.sync_band(band);
                }
            }
            Message::BandGainChanged(band, db) => {
                if band < self.active_bands {
                    self.bands[band].gain_db = db;
                    self.sync_band(band);
                }
            }
            Message::BandQChanged(band, q) => {
                if band < self.active_bands {
                    self.bands[band].q = q;
                    self.sync_band(band);
                }
            }
            Message::CanvasEvent(ev) => match ev {
                EqCanvasEvent::SelectBand(band) => {
                    if band < self.active_bands {
                        self.selected_band = band;
                    }
                }
                EqCanvasEvent::DragBand {
                    band,
                    freq_hz,
                    gain_db,
                } => {
                    if band < self.active_bands {
                        self.selected_band = band;
                        self.bands[band].freq_hz = freq_hz;
                        if self.bands[band].filter_type.uses_gain() {
                            self.bands[band].gain_db = gain_db;
                        }
                        self.sync_band(band);
                    }
                }
                EqCanvasEvent::AdjustQ { band, q } => {
                    if band < self.active_bands {
                        self.selected_band = band;
                        self.bands[band].q = q;
                        self.sync_band(band);
                    }
                }
                EqCanvasEvent::ToggleBypass(band) => {
                    if band < self.active_bands {
                        self.selected_band = band;
                        self.bands[band].enabled = !self.bands[band].enabled;
                        self.sync_band(band);
                    }
                }
            },
            Message::ResetEq => {
                self.preamp_db = 0.0;
                self.params.set_preamp_db(0.0);
                for i in 0..MAX_EQ_BANDS {
                    self.bands[i] = BandConfig::default_for(i);
                    self.sync_band(i);
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let accent = mode_accent(self.mode);

        // 1. Top Bar: Mode icons + Transport + Volume
        let mode_row = row![
            mode_button(
                NoiseMode::Brown,
                icons::ICON_BROWN,
                self.mode == NoiseMode::Brown,
                accent
            ),
            mode_button(
                NoiseMode::Pink,
                icons::ICON_PINK,
                self.mode == NoiseMode::Pink,
                accent
            ),
            mode_button(
                NoiseMode::White,
                icons::ICON_WHITE,
                self.mode == NoiseMode::White,
                accent
            ),
            mode_button(
                NoiseMode::Blocker,
                icons::ICON_BLOCKER,
                self.mode == NoiseMode::Blocker,
                accent
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let play_icon = svg(icons::handle(if self.playing {
            icons::ICON_PAUSE
        } else {
            icons::ICON_PLAY
        }))
        .width(20)
        .height(20);

        let play_btn = tooltip(
            button(container(play_icon).center_x(Length::Fill).center_y(Length::Fill))
                .width(42)
                .height(42)
                .style(move |_theme, status| {
                    let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
                    let bg = if self.playing {
                        if hover { lighten(accent, 0.12) } else { accent }
                    } else if hover {
                        Color::from_rgb8(148, 163, 184)
                    } else {
                        Color::from_rgb8(100, 116, 139)
                    };
                    button::Style {
                        background: Some(Background::Color(bg)),
                        border: Border {
                            radius: 21.0.into(),
                            ..Default::default()
                        },
                        shadow: Shadow {
                            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                            offset: iced::Vector::new(0.0, 2.0),
                            blur_radius: 6.0,
                        },
                        ..Default::default()
                    }
                })
                .on_press(Message::TogglePlay),
            text(if self.playing { "Pause" } else { "Play" }).size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let vol_icon = svg(icons::handle(if self.muted || self.volume == 0.0 {
            icons::ICON_MUTED
        } else {
            icons::ICON_VOLUME
        }))
        .width(18)
        .height(18);

        let mute_btn = tooltip(
            button(container(vol_icon).center_x(Length::Fill).center_y(Length::Fill))
                .width(32)
                .height(32)
                .style(icon_btn_style)
                .on_press(Message::ToggleMute),
            text(if self.muted { "Unmute" } else { "Mute" }).size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let vol_val = if self.muted { 0.0 } else { self.volume };
        let vol_slider = slider(0.0..=1.0, vol_val, Message::VolumeChanged)
            .step(0.01_f32)
            .width(Length::Fill)
            .style(move |_theme, status| slider_style(accent, status));

        let adaptive_btn = tooltip(
            button(
                container(svg(icons::handle(icons::ICON_MIC)).width(17).height(17))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(32)
            .height(32)
            .style(move |_theme, status| {
                let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(Background::Color(if self.adaptive {
                        Color::from_rgba(accent.r, accent.g, accent.b, 0.25)
                    } else if hover {
                        Color::from_rgb8(51, 65, 85)
                    } else {
                        Color::from_rgb8(15, 23, 42)
                    })),
                    border: Border {
                        color: if self.adaptive {
                            accent
                        } else {
                            Color::from_rgb8(51, 65, 85)
                        },
                        width: if self.adaptive { 1.5 } else { 1.0 },
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                }
            })
            .on_press(Message::ToggleAdaptive),
            text(if self.adaptive {
                "Adaptive Room Masking: ON (listening via mic)"
            } else {
                "Adaptive Room Masking: OFF (use mic to auto-adjust)"
            })
            .size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let pan_label = if self.pan.abs() < 0.02 {
            "Center".to_string()
        } else if self.pan > 0.0 {
            format!("R {:.0}%", self.pan * 100.0)
        } else {
            format!("L {:.0}%", -self.pan * 100.0)
        };

        let pan_slider = slider(-1.0..=1.0, self.pan, Message::PanChanged)
            .step(0.02_f32)
            .width(Length::Fill)
            .style(move |_theme, status| slider_style(accent, status));

        let pan_reset_btn = tooltip(
            button(
                text(pan_label)
                    .size(11)
                    .color(Color::from_rgb8(203, 213, 225)),
            )
            .padding([3, 8])
            .style(icon_btn_style)
            .on_press(Message::ResetPan),
            text("Stereo Balance (click to center)").size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let pan_row = row![
            text("Pan").size(11).color(Color::from_rgb8(148, 163, 184)),
            text("L").size(10).color(Color::from_rgb8(100, 116, 139)),
            pan_slider,
            text("R").size(10).color(Color::from_rgb8(100, 116, 139)),
            pan_reset_btn,
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let top_card = container(
            column![
                row![mode_row, space::horizontal(), play_btn, adaptive_btn, mute_btn, vol_slider]
                    .spacing(8)
                    .align_y(Alignment::Center),
                pan_row,
            ]
            .spacing(8),
        )
        .padding([12, 14])
        .width(Length::Fill)
        .style(card_style);

        // 1b. Ambient Polyrhythm Card
        let poly_toggle = tooltip(
            button(
                row![
                    svg(icons::handle(icons::ICON_POLY)).width(16).height(16),
                    text("Poly")
                        .size(11)
                        .color(if self.poly_enabled {
                            Color::from_rgb8(248, 250, 252)
                        } else {
                            Color::from_rgb8(148, 163, 184)
                        }),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([5, 9])
            .style(move |_theme, status| {
                let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(Background::Color(if self.poly_enabled {
                        Color::from_rgba(accent.r, accent.g, accent.b, 0.25)
                    } else if hover {
                        Color::from_rgb8(51, 65, 85)
                    } else {
                        Color::from_rgb8(15, 23, 42)
                    })),
                    border: Border {
                        color: if self.poly_enabled {
                            accent
                        } else {
                            Color::from_rgb8(51, 65, 85)
                        },
                        width: if self.poly_enabled { 1.5 } else { 1.0 },
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                }
            })
            .on_press(Message::TogglePoly),
            text(if self.poly_enabled {
                "Ambient Polyrhythm: ON (click to disable)"
            } else {
                "Ambient Polyrhythm: OFF (gentle stereo cross-swells)"
            })
            .size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let poly_ratio_btn = tooltip(
            button(
                text(self.poly_ratio.label())
                    .size(11)
                    .color(Color::from_rgb8(226, 232, 240)),
            )
            .padding([5, 9])
            .style(icon_btn_style)
            .on_press(Message::CyclePolyRatio),
            text(format!("Ratio: {} (click to cycle)", self.poly_ratio.tooltip())).size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let poly_bpm_slider = slider(
            MIN_POLY_BPM..=MAX_POLY_BPM,
            self.poly_bpm,
            Message::PolyBpmChanged,
        )
        .step(1.0_f32)
        .width(Length::Fill)
        .style(move |_theme, status| slider_style(accent, status));

        let poly_depth_slider = slider(0.0..=1.0, self.poly_depth, Message::PolyDepthChanged)
            .step(0.02_f32)
            .width(Length::Fill)
            .style(move |_theme, status| slider_style(accent, status));

        let poly_card = container(
            row![
                poly_toggle,
                poly_ratio_btn,
                text(format!("{:.0} BPM", self.poly_bpm))
                    .size(11)
                    .color(Color::from_rgb8(148, 163, 184)),
                poly_bpm_slider,
                text(format!("{:.0}%", self.poly_depth * 100.0))
                    .size(11)
                    .color(Color::from_rgb8(148, 163, 184)),
                poly_depth_slider,
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 14])
        .width(Length::Fill)
        .style(card_style);

        // 2. Parametric EQ Card
        let eq_icon = tooltip(
            svg(icons::handle(icons::ICON_EQ)).width(18).height(18),
            text("Parametric EQ — Drag nodes (Freq/Gain), Scroll (Q), Right-click (Bypass)").size(12),
            tooltip::Position::Right,
        )
        .style(tooltip_style);

        let minus_btn = tooltip(
            button(
                container(svg(icons::handle(icons::ICON_MINUS)).width(14).height(14))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(26)
            .height(26)
            .style(icon_btn_style)
            .on_press(Message::SetBandCount(self.active_bands.saturating_sub(1))),
            text("Fewer EQ bands").size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let band_count_badge = tooltip(
            container(
                text(format!("{}B", self.active_bands))
                    .size(12)
                    .color(Color::from_rgb8(226, 232, 240)),
            )
            .padding([4, 8])
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgb8(15, 23, 42))),
                border: Border {
                    color: Color::from_rgb8(51, 65, 85),
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..Default::default()
            }),
            text(format!("Active EQ bands: {} (1–{})", self.active_bands, MAX_EQ_BANDS)).size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let plus_btn = tooltip(
            button(
                container(svg(icons::handle(icons::ICON_PLUS)).width(14).height(14))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(26)
            .height(26)
            .style(icon_btn_style)
            .on_press(Message::SetBandCount(self.active_bands + 1)),
            text("More EQ bands").size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let preamp_ctrl = tooltip(
            row![
                text("Pre").size(11).color(Color::from_rgb8(148, 163, 184)),
                slider(-12.0..=12.0, self.preamp_db, Message::PreampChanged)
                    .step(0.5_f32)
                    .width(72)
                    .style(move |_theme, status| slider_style(accent, status)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(format!("Preamp: {:+.1} dB", self.preamp_db)).size(12),
            tooltip::Position::Bottom,
        )
        .style(tooltip_style);

        let view_toggle_btn = tooltip(
            button(
                container(
                    svg(icons::handle(match self.eq_view {
                        EqView::Sliders => icons::ICON_CURVE,
                        EqView::Parametric => icons::ICON_SLIDERS,
                    }))
                    .width(16)
                    .height(16),
                )
                .center_x(Length::Fill)
                .center_y(Length::Fill),
            )
            .width(28)
            .height(28)
            .style(icon_btn_style)
            .on_press(Message::ToggleEqView),
            text(match self.eq_view {
                EqView::Sliders => "Switch to Advanced Parametric EQ",
                EqView::Parametric => "Switch to Simple Slider EQ",
            })
            .size(12),
            tooltip::Position::Left,
        )
        .style(tooltip_style);

        let reset_btn = tooltip(
            button(
                container(svg(icons::handle(icons::ICON_RESET)).width(16).height(16))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(28)
            .height(28)
            .style(icon_btn_style)
            .on_press(Message::ResetEq),
            text("Reset EQ (0 dB)").size(12),
            tooltip::Position::Left,
        )
        .style(tooltip_style);

        let eq_header = row![
            eq_icon,
            minus_btn,
            band_count_badge,
            plus_btn,
            space::horizontal(),
            preamp_ctrl,
            view_toggle_btn,
            reset_btn,
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let eq_body: Element<'_, Message> = match self.eq_view {
            EqView::Sliders => {
                let mut slider_cols = row![].spacing(6).align_y(Alignment::Center);
                for i in 0..self.active_bands {
                    let b = self.bands[i];
                    let v_slider = vertical_slider(MIN_GAIN_DB..=MAX_GAIN_DB, b.gain_db, move |v| {
                        Message::BandGainChanged(i, v)
                    })
                    .step(0.5_f32)
                    .height(240)
                    .width(22)
                    .style(move |_theme, status| slider_style(accent, status));

                    let freq_str = if b.freq_hz >= 1000.0 {
                        format!("{:.0}k", b.freq_hz / 1000.0)
                    } else {
                        format!("{:.0}", b.freq_hz)
                    };

                    let col_item = tooltip(
                        column![
                            v_slider,
                            text(freq_str)
                                .size(10)
                                .color(Color::from_rgb8(148, 163, 184)),
                        ]
                        .spacing(8)
                        .align_x(Alignment::Center)
                        .width(Length::Fill),
                        text(format!("{:.0} Hz: {:+.1} dB", b.freq_hz, b.gain_db)).size(12),
                        tooltip::Position::Top,
                    )
                    .style(tooltip_style);

                    slider_cols = slider_cols.push(col_item);
                }
                container(slider_cols)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_y(Length::Fill)
                    .into()
            }
            EqView::Parametric => {
                // Interactive Frequency-Response Canvas
                let eq_curve = Element::from(
                    container(
                        canvas(EqCanvas {
                            bands: &self.bands,
                            active_bands: self.active_bands,
                            selected_band: self.selected_band,
                            accent,
                        })
                        .width(Length::Fill)
                        .height(205),
                    )
                    .style(|_theme| container::Style {
                        border: Border {
                            color: Color::from_rgb8(51, 65, 85),
                            width: 1.0,
                            radius: 10.0.into(),
                        },
                        ..Default::default()
                    }),
                )
                .map(Message::CanvasEvent);

                // Band Selector Pills (1..active_bands)
                let mut band_pills = row![].spacing(6).align_y(Alignment::Center);
                for i in 0..self.active_bands {
                    let is_sel = i == self.selected_band;
                    let is_on = self.bands[i].enabled;
                    let pill = button(
                        container(
                            text(format!("{}", i + 1))
                                .size(11)
                                .color(if !is_on {
                                    Color::from_rgb8(100, 116, 139)
                                } else if is_sel {
                                    Color::from_rgb8(15, 23, 42)
                                } else {
                                    Color::from_rgb8(226, 232, 240)
                                }),
                        )
                        .center_x(Length::Fill)
                        .center_y(Length::Fill),
                    )
                    .width(Length::Fill)
                    .height(26)
                    .style(move |_theme, status| {
                        let hover =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);
                        let bg = if is_sel {
                            if is_on {
                                accent
                            } else {
                                Color::from_rgb8(100, 116, 139)
                            }
                        } else if hover {
                            Color::from_rgb8(51, 65, 85)
                        } else {
                            Color::from_rgb8(15, 23, 42)
                        };
                        button::Style {
                            background: Some(Background::Color(bg)),
                            border: Border {
                                color: if is_sel {
                                    accent
                                } else {
                                    Color::from_rgb8(51, 65, 85)
                                },
                                width: 1.0,
                                radius: 6.0.into(),
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(Message::SelectBand(i));

                    band_pills = band_pills.push(pill);
                }

                // Selected Band Inspector
                let sel_idx = self.selected_band.min(self.active_bands - 1);
                let sel = self.bands[sel_idx];

                let bypass_btn = tooltip(
                    button(
                        container(svg(icons::handle(icons::ICON_POWER)).width(16).height(16))
                            .center_x(Length::Fill)
                            .center_y(Length::Fill),
                    )
                    .width(32)
                    .height(32)
                    .style(move |_theme, status| {
                        let hover =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);
                        button::Style {
                            background: Some(Background::Color(if sel.enabled {
                                Color::from_rgba(accent.r, accent.g, accent.b, 0.22)
                            } else if hover {
                                Color::from_rgb8(51, 65, 85)
                            } else {
                                Color::from_rgb8(15, 23, 42)
                            })),
                            border: Border {
                                color: if sel.enabled {
                                    accent
                                } else {
                                    Color::from_rgb8(51, 65, 85)
                                },
                                width: 1.0,
                                radius: 8.0.into(),
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(Message::ToggleBandBypass(sel_idx)),
                    text(if sel.enabled {
                        "Band Enabled (click to bypass)"
                    } else {
                        "Band Bypassed (click to enable)"
                    })
                    .size(12),
                    tooltip::Position::Top,
                )
                .style(tooltip_style);

                let filter_btn = tooltip(
                    button(
                        container(
                            svg(icons::handle(filter_icon_bytes(sel.filter_type)))
                                .width(20)
                                .height(20),
                        )
                        .center_x(Length::Fill)
                        .center_y(Length::Fill),
                    )
                    .width(36)
                    .height(32)
                    .style(icon_btn_style)
                    .on_press(Message::CycleFilterType(sel_idx)),
                    text(format!(
                        "{} — click to cycle filter type",
                        sel.filter_type.tooltip()
                    ))
                    .size(12),
                    tooltip::Position::Top,
                )
                .style(tooltip_style);

                let freq_label = if sel.freq_hz >= 1000.0 {
                    format!("{:.1}k", sel.freq_hz / 1000.0)
                } else {
                    format!("{:.0}", sel.freq_hz)
                };

                let freq_ctrl = tooltip(
                    column![
                        row![
                            text("Hz").size(10).color(Color::from_rgb8(148, 163, 184)),
                            space::horizontal(),
                            text(freq_label)
                                .size(10)
                                .color(Color::from_rgb8(226, 232, 240)),
                        ],
                        slider(
                            0.0..=1.0,
                            freq_to_norm(sel.freq_hz),
                            move |v| Message::BandFreqNormChanged(sel_idx, v)
                        )
                        .step(0.002_f32)
                        .style(move |_theme, status| slider_style(accent, status)),
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                    text(format!("Frequency: {:.0} Hz", sel.freq_hz)).size(12),
                    tooltip::Position::Top,
                )
                .style(tooltip_style);

                let gain_ctrl = tooltip(
                    column![
                        row![
                            text("dB").size(10).color(Color::from_rgb8(148, 163, 184)),
                            space::horizontal(),
                            text(if sel.filter_type.uses_gain() {
                                format!("{:+.1}", sel.gain_db)
                            } else {
                                sel.filter_type.short_label().to_string()
                            })
                            .size(10)
                            .color(Color::from_rgb8(226, 232, 240)),
                        ],
                        slider(MIN_GAIN_DB..=MAX_GAIN_DB, sel.gain_db, move |v| {
                            Message::BandGainChanged(sel_idx, v)
                        })
                        .step(0.5_f32)
                        .style(move |_theme, status| slider_style(accent, status)),
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                    text(if sel.filter_type.uses_gain() {
                        format!("Gain: {:+.1} dB", sel.gain_db)
                    } else {
                        format!("Gain unused for {}", sel.filter_type.short_label())
                    })
                    .size(12),
                    tooltip::Position::Top,
                )
                .style(tooltip_style);

                let q_ctrl = tooltip(
                    column![
                        row![
                            text("Q").size(10).color(Color::from_rgb8(148, 163, 184)),
                            space::horizontal(),
                            text(format!("{:.2}", sel.q))
                                .size(10)
                                .color(Color::from_rgb8(226, 232, 240)),
                        ],
                        slider(MIN_Q..=MAX_Q, sel.q, move |v| Message::BandQChanged(sel_idx, v))
                            .step(0.05_f32)
                            .style(move |_theme, status| slider_style(accent, status)),
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                    text(format!("Q (Bandwidth): {:.2}", sel.q)).size(12),
                    tooltip::Position::Top,
                )
                .style(tooltip_style);

                let inspector_row = row![bypass_btn, filter_btn, freq_ctrl, gain_ctrl, q_ctrl]
                    .spacing(10)
                    .align_y(Alignment::Center);

                column![eq_curve, band_pills, inspector_row]
                    .spacing(12)
                    .into()
            }
        };

        let eq_card = container(column![eq_header, eq_body].spacing(12))
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(card_style);

        let mut root = column![top_card, poly_card, eq_card]
            .spacing(12)
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(err) = &self.audio_error {
            let err_banner = container(
                text(format!("Audio error: {err}"))
                    .size(12)
                    .color(Color::from_rgb8(252, 165, 165)),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgb8(69, 10, 10))),
                border: Border {
                    color: Color::from_rgb8(185, 28, 28),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            });
            root = root.push(err_banner);
        }

        container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgb8(15, 23, 42))),
                ..Default::default()
            })
            .into()
    }
}

fn filter_icon_bytes(ft: FilterType) -> &'static [u8] {
    match ft {
        FilterType::Peaking => icons::ICON_FILTER_PEAK,
        FilterType::LowShelf => icons::ICON_FILTER_LOW_SHELF,
        FilterType::HighShelf => icons::ICON_FILTER_HIGH_SHELF,
        FilterType::HighPass => icons::ICON_FILTER_HPF,
        FilterType::LowPass => icons::ICON_FILTER_LPF,
    }
}

fn mode_button<'a>(
    mode: NoiseMode,
    icon_bytes: &'static [u8],
    active: bool,
    accent: Color,
) -> Element<'a, Message> {
    let icon = svg(icons::handle(icon_bytes)).width(22).height(22);
    let btn = button(container(icon).center_x(Length::Fill).center_y(Length::Fill))
        .width(46)
        .height(42)
        .style(move |_theme, status| {
            let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let bg = if active {
                Color::from_rgba(accent.r, accent.g, accent.b, 0.18)
            } else if hover {
                Color::from_rgb8(51, 65, 85)
            } else {
                Color::from_rgb8(30, 41, 59)
            };
            let border_color = if active {
                accent
            } else if hover {
                Color::from_rgb8(100, 116, 139)
            } else {
                Color::from_rgb8(51, 65, 85)
            };
            button::Style {
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border_color,
                    width: if active { 2.0 } else { 1.0 },
                    radius: 10.0.into(),
                },
                ..Default::default()
            }
        })
        .on_press(Message::SelectMode(mode));

    tooltip(btn, text(mode.tooltip()).size(12), tooltip::Position::Bottom)
        .style(tooltip_style)
        .into()
}

fn mode_accent(mode: NoiseMode) -> Color {
    match mode {
        NoiseMode::Brown => Color::from_rgb8(245, 158, 11),
        NoiseMode::Pink => Color::from_rgb8(236, 72, 153),
        NoiseMode::White => Color::from_rgb8(56, 189, 248),
        NoiseMode::Blocker => Color::from_rgb8(129, 140, 248),
    }
}

fn lighten(c: Color, amount: f32) -> Color {
    Color::from_rgb(
        (c.r + amount).min(1.0),
        (c.g + amount).min(1.0),
        (c.b + amount).min(1.0),
    )
}

fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(30, 41, 59))),
        border: Border {
            color: Color::from_rgb8(51, 65, 85),
            width: 1.0,
            radius: 14.0.into(),
        },
        ..Default::default()
    }
}

fn icon_btn_style(_theme: &Theme, status: button::Status) -> button::Style {
    let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: Some(Background::Color(if hover {
            Color::from_rgb8(51, 65, 85)
        } else {
            Color::from_rgb8(15, 23, 42)
        })),
        border: Border {
            color: Color::from_rgb8(51, 65, 85),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

fn tooltip_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(15, 23, 42))),
        border: Border {
            color: Color::from_rgb8(71, 85, 105),
            width: 1.0,
            radius: 8.0.into(),
        },
        text_color: Some(Color::from_rgb8(241, 245, 249)),
        ..Default::default()
    }
}

fn slider_style(accent: Color, status: slider::Status) -> slider::Style {
    let active = matches!(status, slider::Status::Hovered | slider::Status::Dragged);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(accent),
                Background::Color(Color::from_rgb8(15, 23, 42)),
            ),
            width: 5.0,
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle {
                radius: if active { 7.5 } else { 6.5 },
            },
            background: Background::Color(Color::from_rgb8(248, 250, 252)),
            border_width: 2.0,
            border_color: accent,
        },
    }
}
