use crate::error::{MfltkError, MfltkResult};
use crate::theme::ThemeTokens;
use fltk::enums::Font;
use fltk::misc::Tooltip;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct TypographyState {
    pub uses_style_prefix: bool,
    pub os_raw_fonts: Option<Vec<String>>,
    pub custom_families: BTreeSet<String>,
    pub ui_family: String,
    pub mono_family: String,
    pub user_pinned_ui_font: bool,
}

impl Default for TypographyState {
    fn default() -> Self {
        Self {
            uses_style_prefix: true,
            os_raw_fonts: None,
            custom_families: BTreeSet::new(),
            ui_family: "Helvetica".to_string(),
            mono_family: "Courier".to_string(),
            user_pinned_ui_font: false,
        }
    }
}

thread_local! {
    static TYPOGRAPHY: RefCell<TypographyState> = RefCell::new(TypographyState::default());
}

/// On Linux X11/Wayland, enumerating OS fonts calls `fl_open_display()`, which aborts if no
/// display server is running (e.g. `pytest -m "not gui"` in headless CI). Guard against that.
pub fn can_enumerate_os_fonts() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let has_x11 = std::env::var_os("DISPLAY")
            .filter(|v| !v.is_empty())
            .is_some();
        let has_wayland = std::env::var_os("WAYLAND_DISPLAY")
            .filter(|v| !v.is_empty())
            .is_some();
        has_x11 || has_wayland
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        true
    }
}

fn clean_family_from_raw(raw: &str, uses_style_prefix: bool) -> &str {
    if uses_style_prefix {
        let mut chars = raw.chars();
        if let Some(first) = chars.next() {
            if matches!(first, ' ' | 'B' | 'I' | 'P') {
                return chars.as_str().trim();
            }
        }
    }
    raw.trim()
}

fn ensure_raw_fonts_loaded(st: &mut TypographyState) {
    if st.os_raw_fonts.is_none() && can_enumerate_os_fonts() {
        st.os_raw_fonts = Some(fltk::app::get_font_names());
    }
}

fn default_sans_candidates() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &[
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "Segoe UI",
            "Arial",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "PingFang SC",
            "PingFangSC-Regular",
            ".AppleSystemUIFont",
            "Helvetica Neue",
            "HelveticaNeue",
        ]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &[
            "Noto Sans CJK SC",
            "Source Han Sans SC",
            "WenQuanYi Micro Hei",
            "Ubuntu",
            "Inter",
            "Cantarell",
            "DejaVu Sans",
        ]
    }
}

fn default_mono_candidates() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &[
            "Cascadia Mono",
            "Cascadia Code",
            "Consolas",
            "Courier New",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "SF Mono",
            "SFMono-Regular",
            "Menlo",
            "Menlo-Regular",
            "Monaco",
        ]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &[
            "JetBrains Mono",
            "Fira Code",
            "Ubuntu Mono",
            "Noto Sans Mono",
            "DejaVu Sans Mono",
            "Liberation Mono",
        ]
    }
}

/// Resolves `(clean_family, regular_raw, bold_raw)` if `requested` exists in OS or custom-loaded fonts.
fn resolve_font_pair(
    st: &TypographyState,
    requested: &str,
    explicit_bold: Option<&str>,
) -> Option<(String, String, String)> {
    let target = requested.trim();
    if target.is_empty() {
        return None;
    }

    // Check custom loaded TTF families first.
    if let Some(custom_match) = st
        .custom_families
        .iter()
        .find(|f| f.eq_ignore_ascii_case(target))
    {
        let reg = if st.uses_style_prefix {
            format!(" {custom_match}")
        } else {
            custom_match.clone()
        };
        let bold = if let Some(b_req) = explicit_bold.map(str::trim).filter(|s| !s.is_empty()) {
            if st.uses_style_prefix {
                format!("B{b_req}")
            } else {
                b_req.to_string()
            }
        } else if st.uses_style_prefix {
            format!("B{custom_match}")
        } else {
            custom_match.clone()
        };
        return Some((custom_match.clone(), reg, bold));
    }

    let raw_list = st.os_raw_fonts.as_ref()?;
    if st.uses_style_prefix {
        let mut found_clean: Option<String> = None;
        let mut found_reg: Option<String> = None;
        let mut found_bold: Option<String> = None;

        for raw in raw_list {
            let mut chars = raw.chars();
            let Some(prefix) = chars.next() else {
                continue;
            };
            let rest = chars.as_str().trim();
            if rest.eq_ignore_ascii_case(target) {
                if found_clean.is_none() {
                    found_clean = Some(rest.to_string());
                }
                match prefix {
                    ' ' if found_reg.is_none() => found_reg = Some(raw.clone()),
                    'B' if found_bold.is_none() => found_bold = Some(raw.clone()),
                    _ => {}
                }
            }
        }

        let clean = found_clean?;
        let reg = found_reg.unwrap_or_else(|| format!(" {clean}"));
        let bold = if let Some(b_req) = explicit_bold.map(str::trim).filter(|s| !s.is_empty()) {
            format!("B{b_req}")
        } else {
            found_bold.unwrap_or_else(|| format!("B{clean}"))
        };
        Some((clean, reg, bold))
    } else {
        // CoreText (macOS) & Pango/Wayland (Linux): raw entries have no 1-char style prefix.
        let exact_or_regular = raw_list
            .iter()
            .find(|r| {
                let t = r.trim();
                t.eq_ignore_ascii_case(target)
                    || t.eq_ignore_ascii_case(&format!("{target}-Regular"))
                    || t.eq_ignore_ascii_case(&format!("{target} Regular"))
            })
            .cloned()?;

        let bold = if let Some(b_req) = explicit_bold.map(str::trim).filter(|s| !s.is_empty()) {
            raw_list
                .iter()
                .find(|r| r.trim().eq_ignore_ascii_case(b_req))
                .cloned()
                .unwrap_or_else(|| b_req.to_string())
        } else {
            let bold_candidates = [
                format!("{target} Bold"),
                format!("{target}-Bold"),
                format!("{target}-Semibold"),
                format!("{target} SemiBold"),
                format!("{target}-Medium"),
            ];
            raw_list
                .iter()
                .find(|r| {
                    let t = r.trim();
                    bold_candidates.iter().any(|cand| t.eq_ignore_ascii_case(cand))
                })
                .cloned()
                .unwrap_or_else(|| exact_or_regular.clone())
        };

        Some((target.to_string(), exact_or_regular, bold))
    }
}

fn locale_sans_candidates(locale: &str) -> &'static [&'static str] {
    let lower = locale.to_ascii_lowercase();
    if lower.starts_with("ja") {
        #[cfg(target_os = "windows")]
        {
            return &[
                "Yu Gothic UI",
                "Meiryo UI",
                "Meiryo",
                "MS UI Gothic",
                "Microsoft YaHei UI",
                "Segoe UI",
            ];
        }
        #[cfg(target_os = "macos")]
        {
            return &[
                "Hiragino Sans",
                "Hiragino Kaku Gothic ProN",
                ".AppleSystemUIFont",
                "PingFang SC",
                "Helvetica Neue",
            ];
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            return &[
                "Noto Sans CJK JP",
                "Source Han Sans JP",
                "IPAPGothic",
                "Noto Sans CJK SC",
                "Ubuntu",
                "DejaVu Sans",
            ];
        }
    }
    if lower == "zh-tw" || lower == "zh-hk" || lower == "zh-hant" {
        #[cfg(target_os = "windows")]
        {
            return &[
                "Microsoft JhengHei UI",
                "Microsoft JhengHei",
                "Microsoft YaHei UI",
                "Segoe UI",
            ];
        }
        #[cfg(target_os = "macos")]
        {
            return &[
                "PingFang TC",
                "PingFang SC",
                ".AppleSystemUIFont",
                "Helvetica Neue",
            ];
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            return &[
                "Noto Sans CJK TC",
                "Noto Sans CJK SC",
                "WenQuanYi Micro Hei",
                "Ubuntu",
                "DejaVu Sans",
            ];
        }
    }
    if lower.starts_with("ko") {
        #[cfg(target_os = "windows")]
        {
            return &[
                "Malgun Gothic",
                "Microsoft YaHei UI",
                "Segoe UI",
            ];
        }
        #[cfg(target_os = "macos")]
        {
            return &[
                "Apple SD Gothic Neo",
                ".AppleSystemUIFont",
                "PingFang SC",
            ];
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            return &[
                "Noto Sans CJK KR",
                "Noto Sans CJK SC",
                "Ubuntu",
                "DejaVu Sans",
            ];
        }
    }
    default_sans_candidates()
}

/// Automatically adapts the active system UI font slot to the given `locale` (e.g. switching
/// between Japanese `Yu Gothic UI` / `Hiragino Sans` and Chinese `Microsoft YaHei UI` / `PingFang SC`)
/// unless the developer explicitly pinned a custom UI font.
pub fn sync_locale_font(locale: &str) {
    TYPOGRAPHY.with(|cell| {
        let mut st = cell.borrow_mut();
        if st.user_pinned_ui_font {
            return;
        }
        ensure_raw_fonts_loaded(&mut st);
        for &cand in locale_sans_candidates(locale) {
            if let Some((clean, reg, bold)) = resolve_font_pair(&st, cand, None) {
                if st.ui_family != clean {
                    Font::set_font(Font::Helvetica, &reg);
                    Font::set_font(Font::HelveticaBold, &bold);
                    st.ui_family = clean;
                }
                break;
            }
        }
    });
}
/// Synchronizes global FLTK Tooltip state with ModernFltk's custom rounded 4x4 MSAA Tooltip engine.
/// Native Win95-bordered `Fl_Tooltip` popups are disabled because `Window` renders sleek, rounded,
/// theme-aware floating tooltip bubbles directly inside the window compositor.
pub fn sync_tooltip_theme(tokens: &ThemeTokens) {
    Tooltip::enable(false);
    Tooltip::set_color(tokens.card.to_fltk());
    Tooltip::set_text_color(tokens.card_foreground.to_fltk());
    Tooltip::set_font(Font::Helvetica);
    Tooltip::set_font_size(12);
}

/// Initializes native platform UI & monospace typography slots when `App` starts.
pub fn init_typography(
    initial_theme: &ThemeTokens,
    requested_font: Option<&str>,
    requested_mono: Option<&str>,
) -> MfltkResult<()> {
    let initial_slot0 = fltk::app::get_font(Font::Helvetica);
    let uses_prefix = initial_slot0.starts_with(' ');

    TYPOGRAPHY.with(|cell| {
        let mut st = cell.borrow_mut();
        st.uses_style_prefix = uses_prefix;
        st.os_raw_fonts = None;
        st.custom_families.clear();
        st.ui_family = clean_family_from_raw(&initial_slot0, uses_prefix).to_string();
        let initial_mono = fltk::app::get_font(Font::Courier);
        st.mono_family = clean_family_from_raw(&initial_mono, uses_prefix).to_string();

        ensure_raw_fonts_loaded(&mut st);

        if let Some(explicit_ui) = requested_font {
            let (clean, reg, bold) = resolve_font_pair(&st, explicit_ui, None).ok_or_else(|| {
                MfltkError::General(format!(
                    "Font family '{explicit_ui}' is not available on this system."
                ))
            })?;
            Font::set_font(Font::Helvetica, &reg);
            Font::set_font(Font::HelveticaBold, &bold);
            st.ui_family = clean;
            st.user_pinned_ui_font = true;
        } else {
            st.user_pinned_ui_font = false;
            let active_loc = crate::i18n::active_locale();
            for &cand in locale_sans_candidates(&active_loc) {
                if let Some((clean, reg, bold)) = resolve_font_pair(&st, cand, None) {
                    Font::set_font(Font::Helvetica, &reg);
                    Font::set_font(Font::HelveticaBold, &bold);
                    st.ui_family = clean;
                    break;
                }
            }
        }

        if let Some(explicit_mono) = requested_mono {
            let (clean, reg, bold) =
                resolve_font_pair(&st, explicit_mono, None).ok_or_else(|| {
                    MfltkError::General(format!(
                        "Monospace font family '{explicit_mono}' is not available on this system."
                    ))
                })?;
            Font::set_font(Font::Courier, &reg);
            Font::set_font(Font::CourierBold, &bold);
            st.mono_family = clean;
        } else {
            for &cand in default_mono_candidates() {
                if let Some((clean, reg, bold)) = resolve_font_pair(&st, cand, None) {
                    Font::set_font(Font::Courier, &reg);
                    Font::set_font(Font::CourierBold, &bold);
                    st.mono_family = clean;
                    break;
                }
            }
        }

        Ok(())
    })?;

    fltk::app::set_font(Font::Helvetica);
    fltk::app::set_font_size(14);
    sync_tooltip_theme(initial_theme);
    Ok(())
}

/// Dynamically updates the active UI and/or monospace font families at runtime.
pub fn configure_fonts(
    family: Option<&str>,
    bold_family: Option<&str>,
    mono_family: Option<&str>,
) -> MfltkResult<()> {
    TYPOGRAPHY.with(|cell| {
        let mut st = cell.borrow_mut();
        ensure_raw_fonts_loaded(&mut st);

        if let Some(ui_req) = family {
            let (clean, reg, bold) =
                resolve_font_pair(&st, ui_req, bold_family).ok_or_else(|| {
                    MfltkError::General(format!(
                        "Font family '{ui_req}' is not available on this system."
                    ))
                })?;
            Font::set_font(Font::Helvetica, &reg);
            Font::set_font(Font::HelveticaBold, &bold);
            st.ui_family = clean;
            st.user_pinned_ui_font = true;
        }

        if let Some(mono_req) = mono_family {
            let (clean, reg, bold) = resolve_font_pair(&st, mono_req, None).ok_or_else(|| {
                MfltkError::General(format!(
                    "Monospace font family '{mono_req}' is not available on this system."
                ))
            })?;
            Font::set_font(Font::Courier, &reg);
            Font::set_font(Font::CourierBold, &bold);
            st.mono_family = clean;
        }

        Ok(())
    })
}

/// Parses OpenType/TrueType `name` table (`nameID = 1` Font Family Name, fallback `nameID = 4`)
/// in pure safe Rust so Windows GDI `CreateFontW` receives the exact family face name.
fn parse_opentype_family_name(data: &[u8]) -> Option<String> {
    fn u16_be(d: &[u8], off: usize) -> Option<usize> {
        let s = d.get(off..off.checked_add(2)?)?;
        Some(u16::from_be_bytes([s[0], s[1]]) as usize)
    }
    fn u32_be(d: &[u8], off: usize) -> Option<usize> {
        let s = d.get(off..off.checked_add(4)?)?;
        usize::try_from(u32::from_be_bytes([s[0], s[1], s[2], s[3]])).ok()
    }

    let mut face_off = 0usize;
    if data.get(..4)? == b"ttcf" {
        if u32_be(data, 8)? == 0 {
            return None;
        }
        face_off = u32_be(data, 12)?;
    }
    match data.get(face_off..face_off.checked_add(4)?)? {
        [0, 1, 0, 0] | b"true" | b"OTTO" => {}
        _ => return None,
    }

    let num_tables = u16_be(data, face_off.checked_add(4)?)?;
    let mut name_table: Option<&[u8]> = None;
    for i in 0..num_tables {
        let rec = face_off.checked_add(12 + i.checked_mul(16)?)?;
        if data.get(rec..rec.checked_add(4)?)? == b"name" {
            let off = u32_be(data, rec + 8)?;
            let len = u32_be(data, rec + 12)?;
            name_table = data.get(off..off.checked_add(len)?);
            break;
        }
    }
    let name = name_table?;
    let count = u16_be(name, 2)?;
    let storage_off = u16_be(name, 4)?;
    let storage = name.get(storage_off..)?;

    for target_name_id in [1usize, 4usize] {
        for i in 0..count {
            let rec = 6 + i.checked_mul(12)?;
            let platform = u16_be(name, rec)?;
            let encoding = u16_be(name, rec + 2)?;
            let name_id = u16_be(name, rec + 6)?;
            if name_id != target_name_id {
                continue;
            }
            let is_utf16 = platform == 0 || (platform == 3 && encoding <= 1);
            if !is_utf16 {
                continue;
            }
            let len = u16_be(name, rec + 8)?;
            let off = u16_be(name, rec + 10)?;
            let raw_bytes = storage.get(off..off.checked_add(len)?)?;
            if raw_bytes.len() < 2 || raw_bytes.len() % 2 != 0 {
                continue;
            }
            let units: Vec<u16> = raw_bytes
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            if let Ok(decoded) = String::from_utf16(&units) {
                let trimmed = decoded.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

/// Loads a private `.ttf` / `.otf` / `.ttc` font file into FLTK and returns its family name.
pub fn load_font_file(path: &str) -> MfltkResult<String> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err(MfltkError::General(format!(
            "Font file '{path}' does not exist or is not a regular file."
        )));
    }
    let bytes = std::fs::read(p).map_err(|err| {
        MfltkError::General(format!("Failed to read font file '{path}': {err}"))
    })?;
    let parsed_family = parse_opentype_family_name(&bytes);

    let loaded_name = Font::load_font(p).map_err(|err| {
        MfltkError::General(format!(
            "Failed to load font file '{path}' (invalid or unsupported OpenType/TrueType file): {err}"
        ))
    })?;

    let effective_family = parsed_family.unwrap_or(loaded_name);
    TYPOGRAPHY.with(|cell| {
        let mut st = cell.borrow_mut();
        st.custom_families.insert(effective_family.clone());
    });
    Ok(effective_family)
}

/// Returns deduplicated, sorted font family names available to this `App`.
pub fn available_font_families() -> Vec<String> {
    TYPOGRAPHY.with(|cell| {
        let mut st = cell.borrow_mut();
        ensure_raw_fonts_loaded(&mut st);
        let uses_prefix = st.uses_style_prefix;
        let mut set: BTreeSet<String> = st.custom_families.clone();
        if let Some(ref raw_list) = st.os_raw_fonts {
            for raw in raw_list {
                let cleaned = clean_family_from_raw(raw, uses_prefix);
                if !cleaned.is_empty() {
                    set.insert(cleaned.to_string());
                }
            }
        }
        if set.is_empty() {
            for fallback in fltk::app::fonts() {
                let cleaned = fallback.trim();
                if !cleaned.is_empty() {
                    set.insert(cleaned.to_string());
                }
            }
        }
        set.into_iter().collect()
    })
}

pub fn active_font_families() -> (String, String) {
    TYPOGRAPHY.with(|cell| {
        let st = cell.borrow();
        (st.ui_family.clone(), st.mono_family.clone())
    })
}
