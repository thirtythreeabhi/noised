use crate::dsp::{
    BandConfig, BiquadCoeffs, MAX_EQ_BANDS, MAX_FREQ_HZ, MAX_GAIN_DB, MAX_Q, MIN_FREQ_HZ,
    MIN_GAIN_DB, MIN_Q,
};
use iced::mouse;
use iced::widget::canvas::{self, Frame, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Theme};

const SAMPLE_RATE: f32 = 48_000.0;
const GRID_FREQS: [f32; 8] = [30.0, 60.0, 125.0, 250.0, 500.0, 1000.0, 4000.0, 12000.0];
const GRID_LABELS: [&str; 8] = ["30", "60", "125", "250", "500", "1k", "4k", "12k"];
const GRID_DBS: [f32; 5] = [12.0, 6.0, 0.0, -6.0, -12.0];

#[derive(Debug, Clone)]
pub enum EqCanvasEvent {
    SelectBand(usize),
    DragBand {
        band: usize,
        freq_hz: f32,
        gain_db: f32,
    },
    AdjustQ {
        band: usize,
        q: f32,
    },
    ToggleBypass(usize),
}

pub struct EqCanvas<'a> {
    pub bands: &'a [BandConfig; MAX_EQ_BANDS],
    pub active_bands: usize,
    pub selected_band: usize,
    pub accent: Color,
}

#[derive(Default)]
pub struct DragState {
    dragging_band: Option<usize>,
}

pub fn freq_to_norm(freq_hz: f32) -> f32 {
    let min_l = MIN_FREQ_HZ.ln();
    let max_l = MAX_FREQ_HZ.ln();
    ((freq_hz.clamp(MIN_FREQ_HZ, MAX_FREQ_HZ).ln() - min_l) / (max_l - min_l)).clamp(0.0, 1.0)
}

pub fn norm_to_freq(t: f32) -> f32 {
    let min_l = MIN_FREQ_HZ.ln();
    let max_l = MAX_FREQ_HZ.ln();
    (min_l + t.clamp(0.0, 1.0) * (max_l - min_l)).exp()
}

fn gain_to_y(gain_db: f32, height: f32) -> f32 {
    let t = (MAX_GAIN_DB - gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB)) / (MAX_GAIN_DB - MIN_GAIN_DB);
    t * height
}

fn y_to_gain(y: f32, height: f32) -> f32 {
    let t = (y / height.max(1.0)).clamp(0.0, 1.0);
    MAX_GAIN_DB - t * (MAX_GAIN_DB - MIN_GAIN_DB)
}

fn band_point(cfg: BandConfig, bounds: Rectangle) -> Point {
    let x = freq_to_norm(cfg.freq_hz) * bounds.width;
    let g = if cfg.filter_type.uses_gain() {
        cfg.gain_db
    } else {
        0.0
    };
    let y = gain_to_y(g, bounds.height);
    Point::new(x, y)
}

impl<'a> canvas::Program<EqCanvasEvent> for EqCanvas<'a> {
    type State = DragState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<EqCanvasEvent>> {
        let pos = cursor.position_in(bounds);

        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let pos = pos?;
                // Find closest active band node within 16 px
                let mut best: Option<(usize, f32)> = None;
                for i in 0..self.active_bands {
                    let p = band_point(self.bands[i], bounds);
                    let dist = ((p.x - pos.x).powi(2) + (p.y - pos.y).powi(2)).sqrt();
                    if dist <= 18.0 && best.map_or(true, |(_, d)| dist < d) {
                        best = Some((i, dist));
                    }
                }
                if let Some((band, _)) = best {
                    state.dragging_band = Some(band);
                    return Some(canvas::Action::publish(EqCanvasEvent::SelectBand(band)));
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let pos = pos?;
                for i in 0..self.active_bands {
                    let p = band_point(self.bands[i], bounds);
                    let dist = ((p.x - pos.x).powi(2) + (p.y - pos.y).powi(2)).sqrt();
                    if dist <= 18.0 {
                        return Some(canvas::Action::publish(EqCanvasEvent::ToggleBypass(i)));
                    }
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.dragging_band = None;
                None
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let band = state.dragging_band?;
                let pos = cursor.position_in(bounds).unwrap_or_else(|| {
                    let abs = cursor.position().unwrap_or(Point::ORIGIN);
                    Point::new(
                        (abs.x - bounds.x).clamp(0.0, bounds.width),
                        (abs.y - bounds.y).clamp(0.0, bounds.height),
                    )
                });
                let freq_hz = norm_to_freq(pos.x / bounds.width.max(1.0));
                let gain_db = y_to_gain(pos.y, bounds.height);
                Some(canvas::Action::publish(EqCanvasEvent::DragBand {
                    band,
                    freq_hz,
                    gain_db,
                }))
            }
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let _pos = pos?;
                let dy = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y / 20.0,
                };
                if dy.abs() < 0.001 {
                    return None;
                }
                let band = state.dragging_band.unwrap_or(self.selected_band);
                if band < self.active_bands {
                    let cur_q = self.bands[band].q;
                    let next_q = (cur_q * (1.0 + dy * 0.12)).clamp(MIN_Q, MAX_Q);
                    return Some(canvas::Action::publish(EqCanvasEvent::AdjustQ {
                        band,
                        q: next_q,
                    }));
                }
                None
            }
            _ => None,
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging_band.is_some() {
            return mouse::Interaction::Grabbing;
        }
        if let Some(pos) = cursor.position_in(bounds) {
            for i in 0..self.active_bands {
                let p = band_point(self.bands[i], bounds);
                let dist = ((p.x - pos.x).powi(2) + (p.y - pos.y).powi(2)).sqrt();
                if dist <= 18.0 {
                    return mouse::Interaction::Grab;
                }
            }
        }
        mouse::Interaction::default()
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        // Background
        frame.fill_rectangle(
            Point::ORIGIN,
            bounds.size(),
            Color::from_rgb8(15, 23, 42),
        );

        // Horizontal dB gridlines
        for &db in &GRID_DBS {
            let y = gain_to_y(db, bounds.height);
            let is_zero = db == 0.0;
            frame.stroke(
                &Path::line(Point::new(0.0, y), Point::new(bounds.width, y)),
                Stroke::default()
                    .with_width(if is_zero { 1.2 } else { 0.7 })
                    .with_color(if is_zero {
                        Color::from_rgb8(71, 85, 105)
                    } else {
                        Color::from_rgb8(30, 41, 59)
                    }),
            );
        }

        // Vertical log-frequency gridlines + subtle labels
        for (&freq, &label) in GRID_FREQS.iter().zip(GRID_LABELS.iter()) {
            let x = freq_to_norm(freq) * bounds.width;
            frame.stroke(
                &Path::line(Point::new(x, 0.0), Point::new(x, bounds.height)),
                Stroke::default()
                    .with_width(0.7)
                    .with_color(Color::from_rgb8(30, 41, 59)),
            );
            frame.fill_text(Text {
                content: label.to_string(),
                position: Point::new(x + 3.0, bounds.height - 14.0),
                color: Color::from_rgb8(100, 116, 139),
                size: 10.0.into(),
                ..Default::default()
            });
        }

        // Precompute biquad coefficients for active enabled bands
        let mut coeffs = [BiquadCoeffs::IDENTITY; MAX_EQ_BANDS];
        for i in 0..self.active_bands {
            coeffs[i] = BiquadCoeffs::from_band(SAMPLE_RATE, self.bands[i]);
        }

        // Sample combined EQ curve across width
        let steps = (bounds.width as usize).clamp(80, 240);
        let zero_y = gain_to_y(0.0, bounds.height);

        let curve_path = Path::new(|b| {
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let freq = norm_to_freq(t);
                let mut total_db = 0.0_f32;
                for i in 0..self.active_bands {
                    if self.bands[i].enabled {
                        total_db += coeffs[i].magnitude_db(freq, SAMPLE_RATE);
                    }
                }
                let pt = Point::new(t * bounds.width, gain_to_y(total_db, bounds.height));
                if s == 0 {
                    b.move_to(pt);
                } else {
                    b.line_to(pt);
                }
            }
        });

        let fill_path = Path::new(|b| {
            b.move_to(Point::new(0.0, zero_y));
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let freq = norm_to_freq(t);
                let mut total_db = 0.0_f32;
                for i in 0..self.active_bands {
                    if self.bands[i].enabled {
                        total_db += coeffs[i].magnitude_db(freq, SAMPLE_RATE);
                    }
                }
                b.line_to(Point::new(t * bounds.width, gain_to_y(total_db, bounds.height)));
            }
            b.line_to(Point::new(bounds.width, zero_y));
            b.close();
        });

        frame.fill(
            &fill_path,
            Color::from_rgba(self.accent.r, self.accent.g, self.accent.b, 0.14),
        );
        frame.stroke(
            &curve_path,
            Stroke::default().with_width(2.2).with_color(self.accent),
        );

        // Draw band control nodes
        for i in 0..self.active_bands {
            let cfg = self.bands[i];
            let p = band_point(cfg, bounds);
            let is_selected = i == self.selected_band;

            let node_fill = if !cfg.enabled {
                Color::from_rgb8(51, 65, 85)
            } else if is_selected {
                self.accent
            } else {
                Color::from_rgb8(226, 232, 240)
            };

            let radius = if is_selected { 8.5 } else { 6.5 };
            frame.fill(&Path::circle(p, radius), node_fill);

            if is_selected {
                frame.stroke(
                    &Path::circle(p, radius + 2.0),
                    Stroke::default()
                        .with_width(1.5)
                        .with_color(Color::from_rgb8(248, 250, 252)),
                );
            }
        }

        vec![frame.into_geometry()]
    }
}
