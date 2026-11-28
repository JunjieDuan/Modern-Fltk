use crate::error::{MfltkError, MfltkResult};
use fltk::enums::Color as FltkColor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn shift(self, delta: i16) -> Self {
        let clamp = |c: u8| (i16::from(c) + delta).clamp(0, 255) as u8;
        Self::new(clamp(self.r), clamp(self.g), clamp(self.b))
    }

    /// Blends `self` over `backdrop` at `alpha_pct` (`0..=100`) to simulate smooth translucent fills.
    pub fn blend(self, backdrop: Self, alpha_pct: u8) -> Self {
        let a = u16::from(alpha_pct.min(100));
        let inv = 100u16 - a;
        let mix = |fg: u8, bg: u8| ((u16::from(fg) * a + u16::from(bg) * inv + 50) / 100) as u8;
        Self::new(
            mix(self.r, backdrop.r),
            mix(self.g, backdrop.g),
            mix(self.b, backdrop.b),
        )
    }

    pub fn to_fltk(self) -> FltkColor {
        FltkColor::from_rgb(self.r, self.g, self.b)
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(raw: &str) -> MfltkResult<Self> {
        let trimmed = raw.trim();
        let hex = trimmed.strip_prefix('#').ok_or_else(|| {
            MfltkError::General(format!(
                "Invalid color '{raw}': hex colors must start with '#' (e.g. '#18181B')."
            ))
        })?;
        match hex.len() {
            3 => {
                let r = parse_hex_nibble(&hex[0..1], raw)?;
                let g = parse_hex_nibble(&hex[1..2], raw)?;
                let b = parse_hex_nibble(&hex[2..3], raw)?;
                Ok(Self::new(r * 17, g * 17, b * 17))
            }
            6 => {
                let r = parse_hex_byte(&hex[0..2], raw)?;
                let g = parse_hex_byte(&hex[2..4], raw)?;
                let b = parse_hex_byte(&hex[4..6], raw)?;
                Ok(Self::new(r, g, b))
            }
            _ => Err(MfltkError::General(format!(
                "Invalid hex color '{raw}': expected '#RGB' or '#RRGGBB'."
            ))),
        }
    }
}

fn parse_hex_nibble(s: &str, full: &str) -> MfltkResult<u8> {
    u8::from_str_radix(s, 16)
        .map_err(|_| MfltkError::General(format!("Invalid hex digit in color '{full}'.")))
}

fn parse_hex_byte(s: &str, full: &str) -> MfltkResult<u8> {
    u8::from_str_radix(s, 16)
        .map_err(|_| MfltkError::General(format!("Invalid hex byte in color '{full}'.")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticColor {
    Background,
    Foreground,
    Card,
    CardForeground,
    Primary,
    PrimaryForeground,
    Secondary,
    SecondaryForeground,
    Muted,
    MutedForeground,
    Border,
    FocusRing,
    Danger,
    Success,
    Warning,
}

impl SemanticColor {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "background" => Some(Self::Background),
            "foreground" => Some(Self::Foreground),
            "card" => Some(Self::Card),
            "card_foreground" | "card-foreground" => Some(Self::CardForeground),
            "primary" => Some(Self::Primary),
            "primary_foreground" | "primary-foreground" => Some(Self::PrimaryForeground),
            "secondary" => Some(Self::Secondary),
            "secondary_foreground" | "secondary-foreground" => Some(Self::SecondaryForeground),
            "muted" => Some(Self::Muted),
            "muted_foreground" | "muted-foreground" => Some(Self::MutedForeground),
            "border" => Some(Self::Border),
            "focus_ring" | "focus-ring" => Some(Self::FocusRing),
            "danger" => Some(Self::Danger),
            "success" => Some(Self::Success),
            "warning" => Some(Self::Warning),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpec {
    Semantic(SemanticColor),
    Literal(RgbColor),
}

impl ColorSpec {
    pub fn parse_str(value: &str) -> MfltkResult<Self> {
        let trimmed = value.trim();
        if trimmed.starts_with('#') {
            return Ok(Self::Literal(RgbColor::from_hex(trimmed)?));
        }
        if let Some(sem) = SemanticColor::from_name(trimmed) {
            return Ok(Self::Semantic(sem));
        }
        Err(MfltkError::General(format!(
            "Invalid color '{value}': expected a semantic design token name (e.g. 'foreground', 'muted_foreground', 'primary', 'danger') or hex '#RRGGBB'."
        )))
    }

    pub fn resolve(self, palette: &ThemeTokens) -> RgbColor {
        match self {
            Self::Semantic(sem) => palette.semantic(sem),
            Self::Literal(rgb) => rgb,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeNameBuf {
    bytes: [u8; 40],
    len: u8,
}

impl ThemeNameBuf {
    pub const fn from_static(s: &'static str) -> Self {
        let raw = s.as_bytes();
        let mut bytes = [0u8; 40];
        let cap = if raw.len() < 40 { raw.len() } else { 40 };
        let mut i = 0;
        while i < cap {
            bytes[i] = raw[i];
            i += 1;
        }
        Self {
            bytes,
            len: cap as u8,
        }
    }

    pub fn from_runtime(s: &str) -> Self {
        let mut bytes = [0u8; 40];
        let mut cap = 0usize;
        for ch in s.chars() {
            let clen = ch.len_utf8();
            if cap + clen > 40 {
                break;
            }
            ch.encode_utf8(&mut bytes[cap..]);
            cap += clen;
        }
        Self {
            bytes,
            len: cap as u8,
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("custom")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub name: ThemeNameBuf,
    pub background: RgbColor,
    pub foreground: RgbColor,
    pub card: RgbColor,
    pub card_foreground: RgbColor,
    pub primary: RgbColor,
    pub primary_hover: RgbColor,
    pub primary_pressed: RgbColor,
    pub primary_foreground: RgbColor,
    pub secondary: RgbColor,
    pub secondary_hover: RgbColor,
    pub secondary_pressed: RgbColor,
    pub secondary_foreground: RgbColor,
    pub muted: RgbColor,
    pub muted_foreground: RgbColor,
    pub border: RgbColor,
    pub focus_ring: RgbColor,
    pub danger: RgbColor,
    pub danger_hover: RgbColor,
    pub danger_pressed: RgbColor,
    pub danger_foreground: RgbColor,
    pub success: RgbColor,
    pub success_foreground: RgbColor,
    pub warning: RgbColor,
    pub warning_foreground: RgbColor,
    pub input_bg: RgbColor,
    pub disabled_bg: RgbColor,
    pub disabled_foreground: RgbColor,
    pub disabled_border: RgbColor,
    pub subtle_shadow: Option<RgbColor>,
    pub radius_small: i32,
    pub radius_medium: i32,
    pub spacing_unit: i32,
}

impl ThemeTokens {
    /// Returns a high-contrast, modern text & row selection accent color across all light/dark themes
    /// (preventing white-on-white selection blocks in neutral monochrome themes like `zinc-dark`).
    pub fn text_selection_bg(&self) -> RgbColor {
        let is_achromatic = self.primary.r.abs_diff(self.primary.g) <= 10
            && self.primary.g.abs_diff(self.primary.b) <= 10;
        if is_achromatic {
            let luma = (u16::from(self.background.r)
                + u16::from(self.background.g)
                + u16::from(self.background.b))
                / 3;
            if luma < 128 {
                RgbColor::new(37, 99, 235) // #2563EB royal selection blue on dark surfaces
            } else {
                RgbColor::new(59, 130, 246) // #3B82F6 clear selection blue on light surfaces
            }
        } else {
            self.primary
        }
    }
}

impl ThemeTokens {
    pub fn semantic(&self, token: SemanticColor) -> RgbColor {
        match token {
            SemanticColor::Background => self.background,
            SemanticColor::Foreground => self.foreground,
            SemanticColor::Card => self.card,
            SemanticColor::CardForeground => self.card_foreground,
            SemanticColor::Primary => self.primary,
            SemanticColor::PrimaryForeground => self.primary_foreground,
            SemanticColor::Secondary => self.secondary,
            SemanticColor::SecondaryForeground => self.secondary_foreground,
            SemanticColor::Muted => self.muted,
            SemanticColor::MutedForeground => self.muted_foreground,
            SemanticColor::Border => self.border,
            SemanticColor::FocusRing => self.focus_ring,
            SemanticColor::Danger => self.danger,
            SemanticColor::Success => self.success,
            SemanticColor::Warning => self.warning,
        }
    }
}
