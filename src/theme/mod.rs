pub mod palette;
pub mod typography;
pub mod zinc;

pub use palette::{ColorSpec, RgbColor, SemanticColor, ThemeNameBuf, ThemeTokens};
pub use zinc::{
    resolve_theme_by_name, AVAILABLE_THEME_NAMES, BLUE_DARK, BLUE_LIGHT, EMERALD_DARK,
    EMERALD_LIGHT, ROSE_DARK, ROSE_LIGHT, SLATE_DARK, SLATE_LIGHT, ZINC_DARK, ZINC_LIGHT,
};
