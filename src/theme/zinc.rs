use crate::error::{MfltkError, MfltkResult};
use crate::theme::palette::{RgbColor, ThemeNameBuf, ThemeTokens};

pub const AVAILABLE_THEME_NAMES: &[&str] = &[
    "zinc-light",
    "zinc-dark",
    "slate-light",
    "slate-dark",
    "blue-light",
    "blue-dark",
    "emerald-light",
    "emerald-dark",
    "rose-light",
    "rose-dark",
];

pub const ZINC_LIGHT: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("zinc-light"),
    background: RgbColor::new(0xFF, 0xFF, 0xFF),
    foreground: RgbColor::new(0x09, 0x09, 0x0B),
    card: RgbColor::new(0xFF, 0xFF, 0xFF),
    card_foreground: RgbColor::new(0x09, 0x09, 0x0B),
    primary: RgbColor::new(0x18, 0x18, 0x1B),
    primary_hover: RgbColor::new(0x27, 0x27, 0x2A),
    primary_pressed: RgbColor::new(0x3F, 0x3F, 0x46),
    primary_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    secondary: RgbColor::new(0xF4, 0xF4, 0xF5),
    secondary_hover: RgbColor::new(0xE4, 0xE4, 0xE7),
    secondary_pressed: RgbColor::new(0xD4, 0xD4, 0xD8),
    secondary_foreground: RgbColor::new(0x18, 0x18, 0x1B),
    muted: RgbColor::new(0xF4, 0xF4, 0xF5),
    muted_foreground: RgbColor::new(0x71, 0x71, 0x7A),
    border: RgbColor::new(0xE4, 0xE4, 0xE7),
    focus_ring: RgbColor::new(0x71, 0x71, 0x7A),
    danger: RgbColor::new(0xEF, 0x44, 0x44),
    danger_hover: RgbColor::new(0xDC, 0x26, 0x26),
    danger_pressed: RgbColor::new(0xB9, 0x1C, 0x1C),
    danger_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    success: RgbColor::new(0x16, 0xA3, 0x4A),
    success_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    warning: RgbColor::new(0xD9, 0x77, 0x06),
    warning_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    input_bg: RgbColor::new(0xFF, 0xFF, 0xFF),
    disabled_bg: RgbColor::new(0xF4, 0xF4, 0xF5),
    disabled_foreground: RgbColor::new(0xA1, 0xA1, 0xAA),
    disabled_border: RgbColor::new(0xE4, 0xE4, 0xE7),
    subtle_shadow: Some(RgbColor::new(0xE4, 0xE4, 0xE7)),
    radius_small: 6,
    radius_medium: 8,
    spacing_unit: 4,
};

pub const ZINC_DARK: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("zinc-dark"),
    background: RgbColor::new(0x09, 0x09, 0x0B),
    foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    card: RgbColor::new(0x18, 0x18, 0x1B),
    card_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    primary: RgbColor::new(0xFA, 0xFA, 0xFA),
    primary_hover: RgbColor::new(0xE4, 0xE4, 0xE7),
    primary_pressed: RgbColor::new(0xD4, 0xD4, 0xD8),
    primary_foreground: RgbColor::new(0x18, 0x18, 0x1B),
    secondary: RgbColor::new(0x27, 0x27, 0x2A),
    secondary_hover: RgbColor::new(0x3F, 0x3F, 0x46),
    secondary_pressed: RgbColor::new(0x52, 0x52, 0x5B),
    secondary_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    muted: RgbColor::new(0x27, 0x27, 0x2A),
    muted_foreground: RgbColor::new(0xA1, 0xA1, 0xAA),
    border: RgbColor::new(0x27, 0x27, 0x2A),
    focus_ring: RgbColor::new(0xD4, 0xD4, 0xD8),
    danger: RgbColor::new(0xDC, 0x26, 0x26),
    danger_hover: RgbColor::new(0xEF, 0x44, 0x44),
    danger_pressed: RgbColor::new(0xB9, 0x1C, 0x1C),
    danger_foreground: RgbColor::new(0xFA, 0xFA, 0xFA),
    success: RgbColor::new(0x22, 0xC5, 0x5E),
    success_foreground: RgbColor::new(0x09, 0x09, 0x0B),
    warning: RgbColor::new(0xF5, 0x9E, 0x0B),
    warning_foreground: RgbColor::new(0x09, 0x09, 0x0B),
    input_bg: RgbColor::new(0x12, 0x12, 0x15),
    disabled_bg: RgbColor::new(0x18, 0x18, 0x1B),
    disabled_foreground: RgbColor::new(0x52, 0x52, 0x5B),
    disabled_border: RgbColor::new(0x27, 0x27, 0x2A),
    subtle_shadow: Some(RgbColor::new(0x05, 0x05, 0x07)),
    radius_small: 6,
    radius_medium: 8,
    spacing_unit: 4,
};

pub const SLATE_LIGHT: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("slate-light"),
    background: RgbColor::new(0xF8, 0xFA, 0xFC),
    foreground: RgbColor::new(0x0F, 0x17, 0x2A),
    card: RgbColor::new(0xFF, 0xFF, 0xFF),
    card_foreground: RgbColor::new(0x0F, 0x17, 0x2A),
    primary: RgbColor::new(0x0F, 0x17, 0x2A),
    primary_hover: RgbColor::new(0x1E, 0x29, 0x3B),
    primary_pressed: RgbColor::new(0x33, 0x41, 0x55),
    primary_foreground: RgbColor::new(0xF8, 0xFA, 0xFC),
    secondary: RgbColor::new(0xF1, 0xF5, 0xF9),
    secondary_hover: RgbColor::new(0xE2, 0xE8, 0xF0),
    secondary_pressed: RgbColor::new(0xCB, 0xD5, 0xE1),
    secondary_foreground: RgbColor::new(0x0F, 0x17, 0x2A),
    muted: RgbColor::new(0xF1, 0xF5, 0xF9),
    muted_foreground: RgbColor::new(0x64, 0x74, 0x8B),
    border: RgbColor::new(0xE2, 0xE8, 0xF0),
    focus_ring: RgbColor::new(0x64, 0x74, 0x8B),
    input_bg: RgbColor::new(0xFF, 0xFF, 0xFF),
    ..ZINC_LIGHT
};

pub const SLATE_DARK: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("slate-dark"),
    background: RgbColor::new(0x02, 0x06, 0x17),
    foreground: RgbColor::new(0xF8, 0xFA, 0xFC),
    card: RgbColor::new(0x0F, 0x17, 0x2A),
    card_foreground: RgbColor::new(0xF8, 0xFA, 0xFC),
    primary: RgbColor::new(0xF8, 0xFA, 0xFC),
    primary_hover: RgbColor::new(0xE2, 0xE8, 0xF0),
    primary_pressed: RgbColor::new(0xCB, 0xD5, 0xE1),
    primary_foreground: RgbColor::new(0x0F, 0x17, 0x2A),
    secondary: RgbColor::new(0x1E, 0x29, 0x3B),
    secondary_hover: RgbColor::new(0x33, 0x41, 0x55),
    secondary_pressed: RgbColor::new(0x47, 0x55, 0x69),
    secondary_foreground: RgbColor::new(0xF8, 0xFA, 0xFC),
    muted: RgbColor::new(0x1E, 0x29, 0x3B),
    muted_foreground: RgbColor::new(0x94, 0xA3, 0xB8),
    border: RgbColor::new(0x1E, 0x29, 0x3B),
    focus_ring: RgbColor::new(0x94, 0xA3, 0xB8),
    input_bg: RgbColor::new(0x0B, 0x11, 0x20),
    disabled_bg: RgbColor::new(0x0F, 0x17, 0x2A),
    disabled_foreground: RgbColor::new(0x47, 0x55, 0x69),
    disabled_border: RgbColor::new(0x1E, 0x29, 0x3B),
    ..ZINC_DARK
};

pub const BLUE_LIGHT: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("blue-light"),
    primary: RgbColor::new(0x25, 0x63, 0xEB),
    primary_hover: RgbColor::new(0x1D, 0x4E, 0xD8),
    primary_pressed: RgbColor::new(0x1E, 0x40, 0xAF),
    primary_foreground: RgbColor::new(0xFF, 0xFF, 0xFF),
    focus_ring: RgbColor::new(0x3B, 0x82, 0xF6),
    ..ZINC_LIGHT
};

pub const BLUE_DARK: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("blue-dark"),
    primary: RgbColor::new(0x3B, 0x82, 0xF6),
    primary_hover: RgbColor::new(0x60, 0xA5, 0xFA),
    primary_pressed: RgbColor::new(0x25, 0x63, 0xEB),
    primary_foreground: RgbColor::new(0xFF, 0xFF, 0xFF),
    focus_ring: RgbColor::new(0x60, 0xA5, 0xFA),
    ..ZINC_DARK
};

pub const EMERALD_LIGHT: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("emerald-light"),
    primary: RgbColor::new(0x05, 0x96, 0x69),
    primary_hover: RgbColor::new(0x04, 0x78, 0x57),
    primary_pressed: RgbColor::new(0x06, 0x5F, 0x46),
    primary_foreground: RgbColor::new(0xFF, 0xFF, 0xFF),
    focus_ring: RgbColor::new(0x10, 0xB9, 0x81),
    ..ZINC_LIGHT
};

pub const EMERALD_DARK: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("emerald-dark"),
    primary: RgbColor::new(0x10, 0xB9, 0x81),
    primary_hover: RgbColor::new(0x34, 0xD3, 0x99),
    primary_pressed: RgbColor::new(0x05, 0x96, 0x69),
    primary_foreground: RgbColor::new(0x09, 0x09, 0x0B),
    focus_ring: RgbColor::new(0x34, 0xD3, 0x99),
    ..ZINC_DARK
};

pub const ROSE_LIGHT: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("rose-light"),
    primary: RgbColor::new(0xE1, 0x1D, 0x48),
    primary_hover: RgbColor::new(0xBE, 0x12, 0x3C),
    primary_pressed: RgbColor::new(0x9F, 0x12, 0x39),
    primary_foreground: RgbColor::new(0xFF, 0xFF, 0xFF),
    focus_ring: RgbColor::new(0xF4, 0x3F, 0x5E),
    ..ZINC_LIGHT
};

pub const ROSE_DARK: ThemeTokens = ThemeTokens {
    name: ThemeNameBuf::from_static("rose-dark"),
    primary: RgbColor::new(0xF4, 0x3F, 0x5E),
    primary_hover: RgbColor::new(0xFB, 0x71, 0x85),
    primary_pressed: RgbColor::new(0xE1, 0x1D, 0x48),
    primary_foreground: RgbColor::new(0xFF, 0xFF, 0xFF),
    focus_ring: RgbColor::new(0xFB, 0x71, 0x85),
    ..ZINC_DARK
};

pub fn resolve_theme_by_name(name: &str) -> MfltkResult<ThemeTokens> {
    match name.trim() {
        "zinc-light" => Ok(ZINC_LIGHT),
        "zinc-dark" => Ok(ZINC_DARK),
        "slate-light" => Ok(SLATE_LIGHT),
        "slate-dark" => Ok(SLATE_DARK),
        "blue-light" => Ok(BLUE_LIGHT),
        "blue-dark" => Ok(BLUE_DARK),
        "emerald-light" => Ok(EMERALD_LIGHT),
        "emerald-dark" => Ok(EMERALD_DARK),
        "rose-light" => Ok(ROSE_LIGHT),
        "rose-dark" => Ok(ROSE_DARK),
        other => Err(MfltkError::General(format!(
            "Invalid theme '{other}': supported themes are {}.",
            AVAILABLE_THEME_NAMES.join(", ")
        ))),
    }
}
