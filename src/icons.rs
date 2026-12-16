use iced::widget::svg;

pub fn handle(bytes: &'static [u8]) -> svg::Handle {
    svg::Handle::from_memory(bytes)
}

pub const ICON_BROWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 14c2.5-5 5-5 7.5 0s5 5 7.5 0 3.5-3 5-1"/>
  <path d="M2 18c2.5-3 5-3 7.5 0s5 3 7.5 0 3.5-1.5 5-.5" opacity="0.45"/>
</svg>"##;

pub const ICON_PINK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 18V7"/>
  <path d="M8 18V9"/>
  <path d="M12 18v-7"/>
  <path d="M16 18v-5"/>
  <path d="M20 18v-3"/>
</svg>"##;

pub const ICON_WHITE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12l2-5 2 10 2-12 2 14 2-12 2 10 2-8 2 6 2-3"/>
</svg>"##;

pub const ICON_BLOCKER: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l7 3v5c0 5-3 8.5-7 10-4-1.5-7-5-7-10V6l7-3z"/>
  <path d="M9 12h6"/>
  <path d="M10.5 9.5v5" opacity="0.6"/>
  <path d="M13.5 9.5v5" opacity="0.6"/>
</svg>"##;

pub const ICON_PLAY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#0f172a" stroke="#0f172a" stroke-width="1.5" stroke-linejoin="round">
  <polygon points="7,5 19,12 7,19"/>
</svg>"##;

pub const ICON_PAUSE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#0f172a" stroke="#0f172a" stroke-width="1.5" stroke-linejoin="round">
  <rect x="6.5" y="5" width="3.8" height="14" rx="1"/>
  <rect x="13.7" y="5" width="3.8" height="14" rx="1"/>
</svg>"##;

pub const ICON_VOLUME: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" fill="#cbd5e1" fill-opacity="0.2"/>
  <path d="M15.5 8.5a5 5 0 0 1 0 7"/>
  <path d="M18.5 5.5a9 9 0 0 1 0 13"/>
</svg>"##;

pub const ICON_MUTED: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/>
  <line x1="22" y1="9" x2="16" y2="15"/>
  <line x1="16" y1="9" x2="22" y2="15"/>
</svg>"##;

pub const ICON_RESET: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#cbd5e1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12a9 9 0 1 0 3-6.7L3 8"/>
  <path d="M3 3v5h5"/>
</svg>"##;

pub const ICON_EQ: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#94a3b8" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <line x1="4" y1="21" x2="4" y2="14"/>
  <line x1="4" y1="10" x2="4" y2="3"/>
  <line x1="12" y1="21" x2="12" y2="12"/>
  <line x1="12" y1="8" x2="12" y2="3"/>
  <line x1="20" y1="21" x2="20" y2="16"/>
  <line x1="20" y1="12" x2="20" y2="3"/>
  <circle cx="4" cy="12" r="2"/>
  <circle cx="12" cy="10" r="2"/>
  <circle cx="20" cy="14" r="2"/>
</svg>"##;

pub const ICON_FILTER_PEAK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 16h4c3 0 3.5-8 6-8s3 8 6 8h4"/>
</svg>"##;

pub const ICON_FILTER_LOW_SHELF: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 8h6c3 0 4 8 8 8h6"/>
</svg>"##;

pub const ICON_FILTER_HIGH_SHELF: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 16h6c4 0 5-8 8-8h6"/>
</svg>"##;

pub const ICON_FILTER_HPF: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 19l6-11h13"/>
</svg>"##;

pub const ICON_FILTER_LPF: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 8h13l6 11"/>
</svg>"##;

pub const ICON_POWER: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3v8"/>
  <path d="M6.3 6.3a8 8 0 1 0 11.4 0"/>
</svg>"##;

pub const ICON_MINUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#cbd5e1" stroke-width="2.2" stroke-linecap="round">
  <path d="M6 12h12"/>
</svg>"##;

pub const ICON_PLUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#cbd5e1" stroke-width="2.2" stroke-linecap="round">
  <path d="M12 6v12M6 12h12"/>
</svg>"##;

pub const ICON_MIC: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <rect x="9" y="3" width="6" height="11" rx="3"/>
  <path d="M5 10a7 7 0 0 0 14 0"/>
  <line x1="12" y1="17" x2="12" y2="21"/>
  <line x1="8" y1="21" x2="16" y2="21"/>
</svg>"##;

pub const ICON_CURVE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 15c4 0 5-7 8-7s4 8 7 8 3-4 5-4"/>
  <circle cx="10" cy="8" r="2" fill="#e2e8f0"/>
  <circle cx="17" cy="16" r="2" fill="#e2e8f0"/>
</svg>"##;

pub const ICON_SLIDERS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <line x1="5" y1="20" x2="5" y2="4"/>
  <line x1="12" y1="20" x2="12" y2="4"/>
  <line x1="19" y1="20" x2="19" y2="4"/>
  <circle cx="5" cy="14" r="2" fill="#e2e8f0"/>
  <circle cx="12" cy="8" r="2" fill="#e2e8f0"/>
  <circle cx="19" cy="12" r="2" fill="#e2e8f0"/>
</svg>"##;

pub const ICON_POLY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 12c2.5-5 5-5 7.5 0s5 5 7.5 0 3.5-4 5-2"/>
  <path d="M2 12c1.7 4 3.3 4 5 0s3.3-4 5 0 3.3 4 5 0 3.3-4 5 0" opacity="0.55"/>
</svg>"##;
