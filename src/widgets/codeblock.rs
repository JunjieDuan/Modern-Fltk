use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use fltk::text::{StyleTableEntry, TextBuffer, TextDisplay, WrapMode};
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const TOP_BAR_H: i32 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLang {
    Python,
    Json,
    Toml,
    Sql,
    Bash,
    Log,
    Rust,
    Text,
}

impl CodeLang {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "py" | "python" => Ok(Self::Python),
            "json" => Ok(Self::Json),
            "toml" | "ini" => Ok(Self::Toml),
            "sql" => Ok(Self::Sql),
            "sh" | "bash" | "shell" | "zsh" => Ok(Self::Bash),
            "log" | "logs" => Ok(Self::Log),
            "rs" | "rust" => Ok(Self::Rust),
            "" | "txt" | "text" | "plain" => Ok(Self::Text),
            other => Err(MfltkError::General(format!(
                "Unsupported CodeBlock language '{other}': expected 'python', 'json', 'toml', 'sql', 'bash', 'log', 'rust', or 'text'."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::Json => "json",
            Self::Toml => "toml",
            Self::Sql => "sql",
            Self::Bash => "bash",
            Self::Log => "log",
            Self::Rust => "rust",
            Self::Text => "text",
        }
    }

    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Python => "PYTHON",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Sql => "SQL",
            Self::Bash => "SHELL",
            Self::Log => "LOG",
            Self::Rust => "RUST",
            Self::Text => "TEXT",
        }
    }
}

fn is_keyword(lang: CodeLang, word: &str) -> bool {
    match lang {
        CodeLang::Python => matches!(
            word,
            "def" | "class" | "import" | "from" | "as" | "return" | "if" | "elif" | "else"
                | "for" | "while" | "in" | "not" | "and" | "or" | "with" | "try" | "except"
                | "finally" | "raise" | "async" | "await" | "lambda" | "yield" | "pass"
                | "break" | "continue" | "global" | "nonlocal" | "assert"
        ),
        CodeLang::Rust => matches!(
            word,
            "fn" | "pub" | "struct" | "enum" | "impl" | "trait" | "let" | "mut" | "const"
                | "static" | "use" | "mod" | "match" | "if" | "else" | "for" | "while" | "loop"
                | "return" | "where" | "Self" | "self" | "async" | "await" | "type"
        ),
        CodeLang::Sql => {
            let up = word.to_ascii_uppercase();
            matches!(
                up.as_str(),
                "SELECT" | "FROM" | "WHERE" | "JOIN" | "LEFT" | "RIGHT" | "INNER" | "ON"
                    | "GROUP" | "BY" | "ORDER" | "LIMIT" | "INSERT" | "INTO" | "VALUES"
                    | "UPDATE" | "SET" | "DELETE" | "CREATE" | "TABLE" | "AND" | "OR" | "AS"
                    | "COUNT" | "SUM" | "AVG" | "DESC" | "ASC" | "HAVING"
            )
        }
        CodeLang::Bash => matches!(
            word,
            "if" | "then" | "else" | "fi" | "for" | "do" | "done" | "case" | "esac"
                | "function" | "export" | "local" | "echo" | "cd" | "exit" | "return" | "set"
        ),
        _ => false,
    }
}

fn is_literal_atom(lang: CodeLang, word: &str) -> bool {
    match lang {
        CodeLang::Python => matches!(word, "True" | "False" | "None"),
        CodeLang::Json | CodeLang::Toml | CodeLang::Bash | CodeLang::Rust => {
            matches!(word, "true" | "false" | "null" | "Some" | "None" | "Ok" | "Err")
        }
        CodeLang::Sql => matches!(word.to_ascii_uppercase().as_str(), "NULL" | "TRUE" | "FALSE"),
        _ => false,
    }
}

/// Produces a 1-to-1 UTF-8 byte-aligned style string (`'A'..='G'`) matching `code.as_bytes().len()`.
pub fn compute_syntax_style_string(code: &str, lang: CodeLang) -> String {
    if lang == CodeLang::Text {
        return "A".repeat(code.len());
    }

    let mut out = Vec::with_capacity(code.len());
    for (line_idx, line) in code.split('\n').enumerate() {
        if line_idx > 0 {
            out.push(b'A'); // '\n'
        }
        if lang == CodeLang::Log {
            lex_log_line(line, &mut out);
        } else {
            lex_code_line(line, lang, &mut out);
        }
    }
    // Safety invariant: every pushed byte is ASCII 'A'..='G' and matches exact UTF-8 byte count.
    while out.len() < code.len() {
        out.push(b'A');
    }
    out.truncate(code.len());
    String::from_utf8(out).unwrap_or_else(|_| "A".repeat(code.len()))
}

fn push_char_style(out: &mut Vec<u8>, ch: char, style: u8) {
    for _ in 0..ch.len_utf8() {
        out.push(style);
    }
}

fn lex_log_line(line: &str, out: &mut Vec<u8>) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let up = word.to_ascii_uppercase();
            let st = if matches!(up.as_str(), "ERROR" | "ERR" | "FATAL" | "CRITICAL" | "PANIC" | "FAIL" | "FAILED") {
                b'F'
            } else if matches!(up.as_str(), "WARN" | "WARNING" | "TIMEOUT") {
                b'E'
            } else if matches!(up.as_str(), "INFO" | "OK" | "READY" | "PASS" | "SUCCESS") {
                b'D'
            } else if matches!(up.as_str(), "DEBUG" | "TRACE") {
                b'B'
            } else {
                b'A'
            };
            for &ch in &chars[start..i] {
                push_char_style(out, ch, st);
            }
        } else if c.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_ascii_digit() || matches!(chars[i], ':' | '-' | '.' | 'T' | 'Z'))
            {
                push_char_style(out, chars[i], b'G');
                i += 1;
            }
        } else if c == '"' || c == '\'' {
            let quote = c;
            push_char_style(out, c, b'C');
            i += 1;
            while i < chars.len() {
                let ch = chars[i];
                push_char_style(out, ch, b'C');
                i += 1;
                if ch == quote {
                    break;
                }
            }
        } else {
            push_char_style(out, c, b'A');
            i += 1;
        }
    }
}

fn lex_code_line(line: &str, lang: CodeLang, out: &mut Vec<u8>) {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0usize;

    // TOML [section] header at start of trimmed line
    if lang == CodeLang::Toml {
        let first_non_ws = chars.iter().position(|c| !c.is_whitespace());
        if let Some(pos) = first_non_ws {
            if chars[pos] == '[' {
                for &ch in &chars {
                    push_char_style(out, ch, b'D');
                }
                return;
            }
        }
    }

    while i < n {
        let c = chars[i];

        // Line comments
        let is_hash_comment = c == '#'
            && matches!(
                lang,
                CodeLang::Python | CodeLang::Toml | CodeLang::Bash
            );
        let is_slash_comment =
            c == '/' && i + 1 < n && chars[i + 1] == '/' && lang == CodeLang::Rust;
        let is_sql_comment = c == '-' && i + 1 < n && chars[i + 1] == '-' && lang == CodeLang::Sql;
        if is_hash_comment || is_slash_comment || is_sql_comment {
            while i < n {
                push_char_style(out, chars[i], b'B');
                i += 1;
            }
            break;
        }

        // Decorators (@app / #[derive])
        if (c == '@' && lang == CodeLang::Python)
            || (c == '#' && i + 1 < n && chars[i + 1] == '[' && lang == CodeLang::Rust)
        {
            while i < n && !chars[i].is_whitespace() && chars[i] != '(' {
                push_char_style(out, chars[i], b'G');
                i += 1;
            }
            continue;
        }

        // String literals (and JSON keys before ':')
        if c == '"' || (c == '\'' && lang != CodeLang::Json) {
            let quote = c;
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let mut look = i;
            while look < n && chars[look].is_whitespace() {
                look += 1;
            }
            let style = if lang == CodeLang::Json && look < n && chars[look] == ':' {
                b'D'
            } else {
                b'C'
            };
            for &ch in &chars[start..i] {
                push_char_style(out, ch, style);
            }
            continue;
        }

        // Numbers
        if c.is_ascii_digit() {
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_') {
                push_char_style(out, chars[i], b'E');
                i += 1;
            }
            continue;
        }

        // Identifiers / keywords
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '-') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let mut look = i;
            while look < n && chars[look].is_whitespace() {
                look += 1;
            }
            let style = if (lang == CodeLang::Toml && look < n && chars[look] == '=')
                || is_keyword(lang, &word)
            {
                b'D'
            } else if is_literal_atom(lang, &word) {
                b'E'
            } else {
                b'A'
            };
            for &ch in &chars[start..i] {
                push_char_style(out, ch, style);
            }
            continue;
        }

        push_char_style(out, c, b'A');
        i += 1;
    }
}

fn build_style_table(palette: &ThemeTokens, font_size: i32) -> Vec<StyleTableEntry> {
    vec![
        // 'A': Plain foreground
        StyleTableEntry {
            color: palette.foreground.to_fltk(),
            font: Font::Courier,
            size: font_size,
        },
        // 'B': Comment
        StyleTableEntry {
            color: palette.muted_foreground.to_fltk(),
            font: Font::Courier,
            size: font_size,
        },
        // 'C': String literal
        StyleTableEntry {
            color: palette.success.to_fltk(),
            font: Font::Courier,
            size: font_size,
        },
        // 'D': Keyword / Key / Section
        StyleTableEntry {
            color: palette.primary.to_fltk(),
            font: Font::CourierBold,
            size: font_size,
        },
        // 'E': Number / Literal / Warning
        StyleTableEntry {
            color: palette.warning.to_fltk(),
            font: Font::Courier,
            size: font_size,
        },
        // 'F': Error / Danger
        StyleTableEntry {
            color: palette.danger.to_fltk(),
            font: Font::CourierBold,
            size: font_size,
        },
        // 'G': Timestamp / Decorator
        StyleTableEntry {
            color: palette.primary.blend(palette.foreground, 130).to_fltk(),
            font: Font::Courier,
            size: font_size,
        },
    ]
}

fn apply_codeblock_theme(
    disp: &mut TextDisplay,
    style_buf: &TextBuffer,
    palette: &ThemeTokens,
    line_numbers: bool,
    font_size: i32,
) {
    let code_bg = palette.input_bg.blend(palette.card, 90);
    disp.set_frame(FrameType::FlatBox);
    disp.set_color(code_bg.to_fltk());
    disp.set_text_color(palette.foreground.to_fltk());
    disp.set_text_font(Font::Courier);
    disp.set_text_size(font_size);
    disp.set_selection_color(palette.text_selection_bg().to_fltk());
    disp.set_scrollbar_size(10);

    if line_numbers {
        disp.set_linenumber_width(42);
        disp.set_linenumber_font(Font::Courier);
        disp.set_linenumber_size((font_size - 1).max(10));
        disp.set_linenumber_fgcolor(palette.muted_foreground.to_fltk());
        disp.set_linenumber_bgcolor(palette.muted.blend(code_bg, 150).to_fltk());
        disp.set_linenumber_align(Align::Right);
    } else {
        disp.set_linenumber_width(0);
    }

    let entries = build_style_table(palette, font_size);
    disp.set_highlight_data(style_buf.clone(), entries);
}

struct CodeBlockState {
    widget_id: String,
    code: String,
    lang: CodeLang,
    line_numbers: bool,
    copyable: bool,
    font_size: i32,
    copied_flash_gen: u64,
    copied_active: bool,
    text_buf: TextBuffer,
    style_buf: TextBuffer,
}

fn layout_codeblock_children(
    outer_x: i32,
    outer_y: i32,
    outer_w: i32,
    outer_h: i32,
    header: &mut fltk::widget::Widget,
    disp: &mut TextDisplay,
) {
    let pad = 2;
    let hdr_h = TOP_BAR_H.min((outer_h - 8).max(0));
    header.resize(outer_x + 1, outer_y + 1, (outer_w - 2).max(1), hdr_h);
    let dy = outer_y + 1 + hdr_h;
    let dh = (outer_h - hdr_h - pad - 4).max(1);
    disp.resize(outer_x + 6, dy + 2, (outer_w - 12).max(1), dh);
}

/// Syntax-highlighted read-only monospace code & log viewer built on `fltk::text::TextDisplay`
/// `StyleTableEntry`, featuring line numbers, language badge, 1-click Copy button, and `.append_line`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct CodeBlock {
    outer_group: fltk::group::Group,
    header_bar: fltk::widget::Widget,
    display: TextDisplay,
    state: Rc<RefCell<CodeBlockState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl CodeBlock {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.outer_group.was_deleted() || self.display.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying CodeBlock widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }

    fn sync_buffers(&self) {
        let mut st = self.state.borrow_mut();
        let style_s = compute_syntax_style_string(&st.code, st.lang);
        let code_copy = st.code.clone();
        st.text_buf.set_text(&code_copy);
        st.style_buf.set_text(&style_s);
    }
}

#[pymethods]
impl CodeBlock {
    #[new]
    #[pyo3(signature = (code="", language="text", line_numbers=true, copyable=true, wrap=false, font_size=13))]
    pub fn new(
        code: &str,
        language: &str,
        line_numbers: bool,
        copyable: bool,
        wrap: bool,
        font_size: i32,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("CodeBlock")?;
        if !(9..=32).contains(&font_size) {
            return Err(MfltkError::General(format!(
                "CodeBlock font_size must be between 9 and 32, got {font_size}."
            ))
            .into());
        }
        let parsed_lang = CodeLang::parse(language)?;
        let (_id, widget_id) = runtime::next_entity_id("codeblock")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;

        let iw = 420;
        let ih = 180;
        let mut outer_group = fltk::group::Group::new(0, 0, iw, ih, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut header_bar = fltk::widget::Widget::new(1, 1, iw - 2, TOP_BAR_H, None);
        header_bar.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut display = TextDisplay::new(6, TOP_BAR_H + 3, iw - 12, ih - TOP_BAR_H - 7, None);
        if wrap {
            display.wrap_mode(WrapMode::AtBounds, 0);
        }
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut text_buf = TextBuffer::default();
        let mut style_buf = TextBuffer::default();
        let style_str = compute_syntax_style_string(code, parsed_lang);
        text_buf.set_text(code);
        style_buf.set_text(&style_str);

        display.set_buffer(text_buf.clone());
        apply_codeblock_theme(&mut display, &style_buf, &palette, line_numbers, font_size);

        outer_group.add(&header_bar);
        outer_group.add(&display);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(CodeBlockState {
            widget_id,
            code: code.to_string(),
            lang: parsed_lang,
            line_numbers,
            copyable,
            font_size,
            copied_flash_gen: 0,
            copied_active: false,
            text_buf,
            style_buf,
        }));

        outer_group.draw(move |grp| {
            let full_redraw = grp.damage_type() != fltk::enums::Damage::Child;
            if full_redraw {
                let pal = runtime::current_theme_unchecked();
                let code_bg = pal.input_bg.blend(pal.card, 90);
                primitives::draw_rounded_box(
                    grp.x(),
                    grp.y(),
                    grp.w(),
                    grp.h(),
                    pal.radius_medium,
                    code_bg,
                    Some(pal.border),
                );
            }
            grp.draw_children();
        });

        let copy_hovered = Rc::new(Cell::new(false));
        let st_hdr_draw = Rc::clone(&state);
        let ch_draw = Rc::clone(&copy_hovered);
        header_bar.draw(move |hw| {
            let pal = runtime::current_theme_unchecked();
            let (badge, copyable_flag, copied_now) = {
                let st = st_hdr_draw.borrow();
                (st.lang.badge_label(), st.copyable, st.copied_active)
            };
            let (hx, hy, hw_w, hh) = (hw.x(), hw.y(), hw.w(), hw.h());
            if hw_w <= 12 || hh <= 4 {
                return;
            }
            let bar_bg = pal.muted.blend(pal.card, 128);
            primitives::draw_rounded_box(hx, hy, hw_w, hh, pal.radius_medium - 1, bar_bg, None);
            fltk::draw::draw_rect_fill(hx, hy + hh - 6, hw_w, 6, bar_bg.to_fltk());
            fltk::draw::draw_rect_fill(hx, hy + hh - 1, hw_w, 1, pal.border.to_fltk());

            draw_tinted_icon("code", hx + 10, hy + (hh - 13) / 2, 13, pal.muted_foreground);
            primitives::draw_label_text(
                badge,
                hx + 28,
                hy,
                100,
                hh,
                Font::HelveticaBold,
                11,
                pal.muted_foreground,
                Align::Left | Align::Inside,
            );

            if copyable_flag && hw_w > 120 {
                let copy_txt = if copied_now {
                    crate::i18n::translate_key("@mfltk.codeblock.copied")
                } else {
                    crate::i18n::translate_key("@mfltk.codeblock.copy")
                };
                fltk::draw::set_font(Font::Helvetica, 11);
                let (tw, _) = fltk::draw::measure(&copy_txt, false);
                let bw = (tw.max(24) + 30).clamp(64, 148);
                let bh = 22;
                let bx = hx + hw_w - bw - 8;
                let by = hy + (hh - bh) / 2;
                if ch_draw.get() || copied_now {
                    primitives::draw_rounded_box(
                        bx,
                        by,
                        bw,
                        bh,
                        pal.radius_small.min(5),
                        pal.secondary,
                        Some(pal.border),
                    );
                }
                let icon_name = if copied_now { "check" } else { "copy" };
                let tint = if copied_now {
                    pal.success
                } else if ch_draw.get() {
                    pal.foreground
                } else {
                    pal.muted_foreground
                };
                draw_tinted_icon(icon_name, bx + 7, by + (bh - 12) / 2, 12, tint);
                primitives::draw_label_text(
                    &copy_txt,
                    bx + 22,
                    by,
                    (bw - 26).max(8),
                    bh,
                    Font::Helvetica,
                    11,
                    tint,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
        });

        let st_hdr_handle = Rc::clone(&state);
        let ch_handle = Rc::clone(&copy_hovered);
        let lc_hdr = Rc::clone(&lifecycle);
        header_bar.handle(move |hw, ev| {
            let (copyable_flag, copied_now) = {
                let st = st_hdr_handle.borrow();
                (st.copyable, st.copied_active)
            };
            if !copyable_flag {
                return false;
            }
            let copy_txt = if copied_now {
                crate::i18n::translate_key("@mfltk.codeblock.copied")
            } else {
                crate::i18n::translate_key("@mfltk.codeblock.copy")
            };
            fltk::draw::set_font(Font::Helvetica, 11);
            let (tw, _) = fltk::draw::measure(&copy_txt, false);
            let bw = (tw.max(24) + 30).clamp(64, 148);
            let bh = 22;
            let bx = hw.x() + hw.w() - bw - 8;
            let by = hw.y() + (hw.h() - bh) / 2;
            let mx = runtime::ev_x();
            let my = runtime::ev_y();
            let hit = hw.w() > 120 && mx >= bx && mx < bx + bw && my >= by && my < by + bh;

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    if ch_handle.replace(false) {
                        request_widget_redraw(hw);
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(Cursor::Default);
                        }
                    }
                    true
                }
                FltkEvent::Move => {
                    if ch_handle.replace(hit) != hit {
                        request_widget_redraw(hw);
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(if hit { Cursor::Hand } else { Cursor::Default });
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left && hit => {
                    let (txt, gen_id) = {
                        let mut st = st_hdr_handle.borrow_mut();
                        st.copied_flash_gen = st.copied_flash_gen.wrapping_add(1);
                        st.copied_active = true;
                        (st.code.clone(), st.copied_flash_gen)
                    };
                    let _ = runtime::clipboard_set_text(&txt);
                    request_widget_redraw(hw);

                    let st_timer = Rc::clone(&st_hdr_handle);
                    let hw_timer = hw.clone();
                    let lc_timer = Rc::clone(&lc_hdr);
                    fltk::app::add_timeout3(1.2, move |_| {
                        if lc_timer.is_closed() || hw_timer.was_deleted() {
                            return;
                        }
                        let should_redraw = {
                            if let Ok(mut st) = st_timer.try_borrow_mut() {
                                if st.copied_flash_gen == gen_id {
                                    st.copied_active = false;
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        };
                        if should_redraw {
                            request_widget_redraw(&hw_timer);
                        }
                    });
                    true
                }
                _ => false,
            }
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, true)));
        let Some(outer_w) = fltk::widget::Widget::from_dyn_widget(&outer_group) else {
            return Err(MfltkError::General(
                "Failed to upcast CodeBlock Group to Widget.".to_string(),
            )
            .into());
        };

        let hdr_relayout = header_bar.clone();
        let disp_relayout = display.clone();
        parent.add_child(ChildElement::leaf_with_hook(
            outer_w.clone(),
            Rc::clone(&constraints),
            move |x, y, w, h| {
                if !hdr_relayout.was_deleted() && !disp_relayout.was_deleted() {
                    let mut hdr = hdr_relayout.clone();
                    let mut disp = disp_relayout.clone();
                    layout_codeblock_children(x, y, w, h, &mut hdr, &mut disp);
                }
            },
        ))?;

        let win_id = lifecycle.window_id;
        let mut disp_theme = display.clone();
        let st_theme = Rc::clone(&state);
        let ow_theme = outer_w.clone();
        runtime::register_window_refresh_hook(win_id, move |tokens| {
            if !disp_theme.was_deleted() {
                let (sbuf, lnums, fsz) = {
                    let st = st_theme.borrow();
                    (st.style_buf.clone(), st.line_numbers, st.font_size)
                };
                apply_codeblock_theme(&mut disp_theme, &sbuf, tokens, lnums, fsz);
                request_widget_redraw(&ow_theme);
            }
        })?;

        // Detach TextBuffers BEFORE Fl_Window::delete destroys TextDisplay!
        let mut disp_cleanup = display.clone();
        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if !disp_cleanup.was_deleted() {
                if let Ok(st) = st_cleanup.try_borrow() {
                    disp_cleanup.unset_highlight_data(st.style_buf.clone());
                }
                disp_cleanup.set_buffer(None);
            }
        })?;

        Ok(Self {
            outer_group,
            header_bar,
            display,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[pyo3(signature = (code, language=None))]
    pub fn set_code<'py>(
        slf: Bound<'py, Self>,
        code: &str,
        language: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed_opt = match language {
            Some(l) => Some(CodeLang::parse(l)?),
            None => None,
        };
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.code = code.to_string();
                if let Some(nl) = parsed_opt {
                    st.lang = nl;
                }
            }
            this.sync_buffers();
            request_widget_redraw(&this.header_bar);
            this.display.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_language<'py>(slf: Bound<'py, Self>, language: &str) -> PyResult<Bound<'py, Self>> {
        let nl = CodeLang::parse(language)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().lang = nl;
            this.sync_buffers();
            request_widget_redraw(&this.header_bar);
            this.display.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (line, auto_scroll=true))]
    pub fn append_line<'py>(
        slf: Bound<'py, Self>,
        line: &str,
        auto_scroll: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let line_count = {
                let mut st = this.state.borrow_mut();
                if !st.code.is_empty() && !st.code.ends_with('\n') {
                    st.code.push('\n');
                }
                st.code.push_str(line);
                st.code.lines().count().max(1)
            };
            this.sync_buffers();
            let mut disp = this.display.clone();
            if auto_scroll {
                disp.scroll(line_count as i32, 0);
            }
            disp.redraw();
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().code.clear();
            this.sync_buffers();
            this.display.clone().redraw();
        }
        Ok(slf)
    }

    pub fn copy_to_clipboard(&self) -> PyResult<()> {
        self.ensure_alive()?;
        let txt = self.state.borrow().code.clone();
        runtime::clipboard_set_text(&txt)?;
        Ok(())
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("CodeBlock width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("CodeBlock height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (weight=1.0))]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let Some(ow) = fltk::widget::Widget::from_dyn_widget(&this.outer_group) else {
                return Ok(slf);
            };
            set_constraints_visible(&this.constraints, &ow, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.display.as_base_widget(), text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.display.as_base_widget(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn code(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().code.clone())
    }

    #[getter]
    pub fn language(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().lang.as_str().to_string())
    }

    #[getter]
    pub fn line_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(if st.code.is_empty() {
            0
        } else {
            st.code.lines().count()
        })
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}
