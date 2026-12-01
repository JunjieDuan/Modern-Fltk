use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::codeblock::{compute_syntax_style_string, CodeLang};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app;
use fltk::draw;
use fltk::enums::{Align, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const PAD_X: i32 = 14;
const PAD_Y: i32 = 12;
const BLOCK_GAP: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpanStyle {
    Normal,
    Bold,
    InlineCode,
}

#[derive(Clone)]
struct InlineSpan {
    style: SpanStyle,
    text: String,
}

#[derive(Clone)]
enum MdBlock {
    Heading {
        level: u8,
        spans: Vec<InlineSpan>,
    },
    Paragraph {
        spans: Vec<InlineSpan>,
    },
    Quote {
        spans: Vec<InlineSpan>,
    },
    ListItem {
        ordered_num: Option<usize>,
        spans: Vec<InlineSpan>,
    },
    CodeFence {
        lang: CodeLang,
        lines: Vec<(String, String)>, // (line_text, byte_style_str)
    },
    Rule,
}

fn parse_inline_spans(raw: &str) -> Vec<InlineSpan> {
    let chars: Vec<char> = raw.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut cur_normal = String::new();
    let mut out = Vec::new();

    let flush_normal = |buf: &mut String, dest: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            dest.push(InlineSpan {
                style: SpanStyle::Normal,
                text: std::mem::take(buf),
            });
        }
    };

    while i < n {
        if chars[i] == '`' {
            let mut end = i + 1;
            while end < n && chars[end] != '`' {
                end += 1;
            }
            if end < n && end > i + 1 {
                flush_normal(&mut cur_normal, &mut out);
                let code_txt: String = chars[i + 1..end].iter().collect();
                out.push(InlineSpan {
                    style: SpanStyle::InlineCode,
                    text: code_txt,
                });
                i = end + 1;
                continue;
            }
        }
        if chars[i] == '*' && i + 1 < n && chars[i + 1] == '*' {
            let mut end = i + 2;
            while end + 1 < n && !(chars[end] == '*' && chars[end + 1] == '*') {
                end += 1;
            }
            if end + 1 < n && end > i + 2 {
                flush_normal(&mut cur_normal, &mut out);
                let bold_txt: String = chars[i + 2..end].iter().collect();
                out.push(InlineSpan {
                    style: SpanStyle::Bold,
                    text: bold_txt,
                });
                i = end + 2;
                continue;
            }
        }
        cur_normal.push(chars[i]);
        i += 1;
    }
    flush_normal(&mut cur_normal, &mut out);
    out
}

fn parse_markdown_blocks(md: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let mut lines_iter = md.lines().peekable();
    let mut ordered_counter = 0usize;

    while let Some(line) = lines_iter.next() {
        let trimmed_end = line.trim_end();
        let trimmed = trimmed_end.trim_start();

        if let Some(fence_lang) = trimmed.strip_prefix("```") {
            ordered_counter = 0;
            let lang = CodeLang::parse(fence_lang).unwrap_or(CodeLang::Text);
            let mut raw_code_lines = Vec::new();
            for next_line in lines_iter.by_ref() {
                if next_line.trim_start().starts_with("```") {
                    break;
                }
                raw_code_lines.push(next_line.to_string());
            }
            let styled_lines: Vec<(String, String)> = raw_code_lines
                .into_iter()
                .map(|l| {
                    let st = compute_syntax_style_string(&l, lang);
                    (l, st)
                })
                .collect();
            blocks.push(MdBlock::CodeFence {
                lang,
                lines: styled_lines,
            });
            continue;
        }

        if trimmed.is_empty() {
            ordered_counter = 0;
            continue;
        }

        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            ordered_counter = 0;
            blocks.push(MdBlock::Rule);
            continue;
        }

        if let Some(h3) = trimmed.strip_prefix("### ") {
            ordered_counter = 0;
            blocks.push(MdBlock::Heading {
                level: 3,
                spans: parse_inline_spans(h3.trim()),
            });
            continue;
        }
        if let Some(h2) = trimmed.strip_prefix("## ") {
            ordered_counter = 0;
            blocks.push(MdBlock::Heading {
                level: 2,
                spans: parse_inline_spans(h2.trim()),
            });
            continue;
        }
        if let Some(h1) = trimmed.strip_prefix("# ") {
            ordered_counter = 0;
            blocks.push(MdBlock::Heading {
                level: 1,
                spans: parse_inline_spans(h1.trim()),
            });
            continue;
        }

        if let Some(qt) = trimmed.strip_prefix("> ") {
            ordered_counter = 0;
            blocks.push(MdBlock::Quote {
                spans: parse_inline_spans(qt.trim()),
            });
            continue;
        }

        if let Some(ul) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ordered_counter = 0;
            blocks.push(MdBlock::ListItem {
                ordered_num: None,
                spans: parse_inline_spans(ul.trim()),
            });
            continue;
        }

        // Ordered list `1. item`
        if let Some(dot_pos) = trimmed.find(". ") {
            if dot_pos > 0 && trimmed[..dot_pos].chars().all(|c| c.is_ascii_digit()) {
                ordered_counter += 1;
                let num = trimmed[..dot_pos].parse::<usize>().unwrap_or(ordered_counter);
                blocks.push(MdBlock::ListItem {
                    ordered_num: Some(num),
                    spans: parse_inline_spans(trimmed[dot_pos + 2..].trim()),
                });
                continue;
            }
        }

        ordered_counter = 0;
        blocks.push(MdBlock::Paragraph {
            spans: parse_inline_spans(trimmed),
        });
    }

    blocks
}

#[derive(Clone)]
struct WrappedToken {
    style: SpanStyle,
    text: String,
    w: i32,
}

fn measure_token(style: SpanStyle, text: &str, base_size: i32, force_bold: bool) -> i32 {
    let font = match style {
        SpanStyle::InlineCode => Font::Courier,
        SpanStyle::Bold => Font::HelveticaBold,
        SpanStyle::Normal => {
            if force_bold {
                Font::HelveticaBold
            } else {
                Font::Helvetica
            }
        }
    };
    let fsz = if style == SpanStyle::InlineCode {
        (base_size - 1).max(11)
    } else {
        base_size
    };
    draw::set_font(font, fsz);
    let (w, _) = draw::measure(text, false);
    let raw = if w > 0 {
        w
    } else {
        (text.chars().count() as i32) * (fsz / 2 + 1)
    };
    if style == SpanStyle::InlineCode {
        raw + 10
    } else {
        raw
    }
}

/// Splits spans into word/CJK tokens and wraps them across lines fitting within `max_w`.
fn layout_wrapped_lines(
    spans: &[InlineSpan],
    max_w: i32,
    font_size: i32,
    force_bold: bool,
) -> Vec<Vec<WrappedToken>> {
    let avail = max_w.max(32);
    let mut lines: Vec<Vec<WrappedToken>> = Vec::new();
    let mut cur_line: Vec<WrappedToken> = Vec::new();
    let mut cur_w = 0i32;

    for sp in spans {
        if sp.style == SpanStyle::InlineCode {
            let tw = measure_token(SpanStyle::InlineCode, &sp.text, font_size, force_bold);
            if !cur_line.is_empty() && cur_w + tw > avail {
                lines.push(std::mem::take(&mut cur_line));
                cur_w = 0;
            }
            cur_line.push(WrappedToken {
                style: SpanStyle::InlineCode,
                text: sp.text.clone(),
                w: tw,
            });
            cur_w += tw + 2;
            continue;
        }

        // Split normal/bold text into atomic words / individual CJK characters for clean CJK + English wrap
        let mut units: Vec<String> = Vec::new();
        let mut ascii_buf = String::new();
        for ch in sp.text.chars() {
            if ch.is_ascii() && !ch.is_whitespace() {
                ascii_buf.push(ch);
            } else {
                if !ascii_buf.is_empty() {
                    units.push(std::mem::take(&mut ascii_buf));
                }
                units.push(ch.to_string());
            }
        }
        if !ascii_buf.is_empty() {
            units.push(ascii_buf);
        }

        for u in units {
            if u == " " && cur_line.is_empty() {
                continue;
            }
            let tw = measure_token(sp.style, &u, font_size, force_bold);
            if !cur_line.is_empty() && cur_w + tw > avail {
                lines.push(std::mem::take(&mut cur_line));
                cur_w = 0;
                if u == " " {
                    continue;
                }
            }
            cur_line.push(WrappedToken {
                style: sp.style,
                text: u,
                w: tw,
            });
            cur_w += tw;
        }
    }
    if !cur_line.is_empty() {
        lines.push(cur_line);
    }
    if lines.is_empty() {
        lines.push(Vec::new());
    }
    lines
}

fn measure_or_draw_markdown(
    blocks: &[MdBlock],
    ox: i32,
    oy: i32,
    avail_w: i32,
    palette: &ThemeTokens,
    do_draw: bool,
) -> i32 {
    let inner_w = (avail_w - PAD_X * 2).max(40);
    let base_x = ox + PAD_X;
    let mut cy = oy + PAD_Y;

    for (b_idx, block) in blocks.iter().enumerate() {
        if b_idx > 0 {
            cy += BLOCK_GAP;
        }
        match block {
            MdBlock::Heading { level, spans } => {
                let (fsz, line_h) = match level {
                    1 => (21, 30),
                    2 => (17, 25),
                    _ => (15, 22),
                };
                let wrapped = layout_wrapped_lines(spans, inner_w, fsz, true);
                for line_tokens in &wrapped {
                    if do_draw {
                        draw_token_line(line_tokens, base_x, cy, line_h, fsz, true, palette.foreground, palette);
                    }
                    cy += line_h;
                }
                if *level == 1 {
                    cy += 4;
                    if do_draw {
                        draw::draw_rect_fill(base_x, cy, inner_w, 1, palette.border.to_fltk());
                    }
                    cy += 3;
                }
            }
            MdBlock::Paragraph { spans } => {
                let wrapped = layout_wrapped_lines(spans, inner_w, 13, false);
                let line_h = 21;
                for line_tokens in &wrapped {
                    if do_draw {
                        draw_token_line(
                            line_tokens,
                            base_x,
                            cy,
                            line_h,
                            13,
                            false,
                            palette.foreground,
                            palette,
                        );
                    }
                    cy += line_h;
                }
            }
            MdBlock::Quote { spans } => {
                let text_w = (inner_w - 18).max(24);
                let wrapped = layout_wrapped_lines(spans, text_w, 13, false);
                let line_h = 21;
                let block_h = (wrapped.len() as i32) * line_h + 6;
                if do_draw {
                    primitives::draw_rounded_box(
                        base_x,
                        cy,
                        3,
                        block_h,
                        1,
                        palette.primary,
                        None,
                    );
                }
                let mut qy = cy + 3;
                for line_tokens in &wrapped {
                    if do_draw {
                        draw_token_line(
                            line_tokens,
                            base_x + 14,
                            qy,
                            line_h,
                            13,
                            false,
                            palette.muted_foreground,
                            palette,
                        );
                    }
                    qy += line_h;
                }
                cy += block_h;
            }
            MdBlock::ListItem { ordered_num, spans } => {
                let indent = 22;
                let wrapped = layout_wrapped_lines(spans, (inner_w - indent).max(24), 13, false);
                let line_h = 21;
                if do_draw {
                    if let Some(num) = ordered_num {
                        primitives::draw_label_text(
                            &format!("{num}."),
                            base_x,
                            cy,
                            indent - 2,
                            line_h,
                            Font::HelveticaBold,
                            12,
                            palette.muted_foreground,
                            Align::Left | Align::Inside,
                        );
                    } else {
                        primitives::set_ambient_surface(palette.card);
                        primitives::draw_circle_disc(
                            base_x + 5,
                            cy + (line_h - 5) / 2,
                            5,
                            palette.primary,
                            None,
                        );
                    }
                }
                for line_tokens in &wrapped {
                    if do_draw {
                        draw_token_line(
                            line_tokens,
                            base_x + indent,
                            cy,
                            line_h,
                            13,
                            false,
                            palette.foreground,
                            palette,
                        );
                    }
                    cy += line_h;
                }
            }
            MdBlock::CodeFence { lang, lines } => {
                let hdr_h = 24;
                let line_h = 19;
                let body_lines = lines.len().max(1) as i32;
                let box_h = hdr_h + body_lines * line_h + 12;
                if do_draw {
                    let code_bg = palette.input_bg.blend(palette.card, 90);
                    primitives::draw_rounded_box(
                        base_x,
                        cy,
                        inner_w,
                        box_h,
                        palette.radius_small,
                        code_bg,
                        Some(palette.border),
                    );
                    draw::draw_rect_fill(
                        base_x + 1,
                        cy + hdr_h,
                        (inner_w - 2).max(1),
                        1,
                        palette.border.to_fltk(),
                    );
                    primitives::draw_label_text(
                        lang.badge_label(),
                        base_x + 10,
                        cy,
                        inner_w - 20,
                        hdr_h,
                        Font::HelveticaBold,
                        10,
                        palette.muted_foreground,
                        Align::Left | Align::Inside,
                    );

                    draw::push_clip(base_x + 8, cy + hdr_h + 4, (inner_w - 16).max(8), box_h - hdr_h - 6);
                    let mut ly = cy + hdr_h + 5;
                    for (txt, st_bytes) in lines {
                        draw_styled_code_line(txt, st_bytes, base_x + 10, ly, line_h, palette);
                        ly += line_h;
                    }
                    draw::pop_clip();
                }
                cy += box_h;
            }
            MdBlock::Rule => {
                cy += 4;
                if do_draw {
                    draw::draw_rect_fill(base_x, cy, inner_w, 1, palette.border.to_fltk());
                }
                cy += 5;
            }
        }
    }

    (cy - oy + PAD_Y).max(36)
}

#[allow(clippy::too_many_arguments)]
fn draw_token_line(
    tokens: &[WrappedToken],
    start_x: i32,
    y: i32,
    line_h: i32,
    font_size: i32,
    force_bold: bool,
    default_fg: crate::theme::RgbColor,
    palette: &ThemeTokens,
) {
    let mut cx = start_x;
    for tok in tokens {
        match tok.style {
            SpanStyle::InlineCode => {
                let pill_h = (line_h - 3).max(14);
                let py = y + (line_h - pill_h) / 2;
                primitives::draw_rounded_box(
                    cx,
                    py,
                    tok.w,
                    pill_h,
                    4,
                    palette.secondary,
                    None,
                );
                primitives::draw_label_text(
                    &tok.text,
                    cx + 5,
                    py,
                    (tok.w - 8).max(4),
                    pill_h,
                    Font::Courier,
                    (font_size - 1).max(11),
                    palette.foreground,
                    Align::Left | Align::Inside,
                );
                cx += tok.w + 2;
            }
            SpanStyle::Bold | SpanStyle::Normal => {
                let font = if tok.style == SpanStyle::Bold || force_bold {
                    Font::HelveticaBold
                } else {
                    Font::Helvetica
                };
                primitives::draw_label_text(
                    &tok.text,
                    cx,
                    y,
                    tok.w + 4,
                    line_h,
                    font,
                    font_size,
                    default_fg,
                    Align::Left | Align::Inside,
                );
                cx += tok.w;
            }
        }
    }
}

fn draw_styled_code_line(
    line: &str,
    style_bytes: &str,
    x: i32,
    y: i32,
    line_h: i32,
    palette: &ThemeTokens,
) {
    let sb = style_bytes.as_bytes();
    let mut byte_idx = 0usize;
    let mut cur_style = b'A';
    let mut run = String::new();
    let mut cx = x;

    let flush_run = |r: &mut String, st: u8, cur_x: &mut i32| {
        if r.is_empty() {
            return;
        }
        let (font, col) = match st {
            b'B' => (Font::Courier, palette.muted_foreground),
            b'C' => (Font::Courier, palette.success),
            b'D' => (Font::CourierBold, palette.primary),
            b'E' => (Font::Courier, palette.warning),
            b'F' => (Font::CourierBold, palette.danger),
            b'G' => (Font::Courier, palette.primary.blend(palette.foreground, 130)),
            _ => (Font::Courier, palette.foreground),
        };
        draw::set_font(font, 12);
        let (rw, _) = draw::measure(r, false);
        let w = if rw > 0 {
            rw
        } else {
            (r.chars().count() as i32) * 7
        };
        primitives::draw_label_text(
            r,
            *cur_x,
            y,
            w + 4,
            line_h,
            font,
            12,
            col,
            Align::Left | Align::Inside,
        );
        *cur_x += w;
        r.clear();
    };

    for ch in line.chars() {
        let st = sb.get(byte_idx).copied().unwrap_or(b'A');
        if st != cur_style && !run.is_empty() {
            flush_run(&mut run, cur_style, &mut cx);
        }
        cur_style = st;
        run.push(ch);
        byte_idx += ch.len_utf8();
    }
    flush_run(&mut run, cur_style, &mut cx);
}

struct MarkdownState {
    widget_id: String,
    raw: String,
    blocks: Vec<MdBlock>,
    scrollable: bool,
    scroll_y: i32,
    content_h: i32,
}

/// Pure-Rust native Markdown renderer supporting `#/##/###` headings, `**bold**`, `` `inline code` ``,
/// bullet & numbered lists, blockquotes, horizontal rules, and syntax-colored fenced code blocks.
#[pyclass(module = "modernfltk", unsendable)]
pub struct MarkdownView {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<MarkdownState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl MarkdownView {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying MarkdownView widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl MarkdownView {
    #[new]
    #[pyo3(signature = (markdown="", scrollable=true))]
    pub fn new(markdown: &str, scrollable: bool) -> PyResult<Self> {
        let parent = runtime::require_active_container("MarkdownView")?;
        let (_id, widget_id) = runtime::next_entity_id("markdown")?;
        let lifecycle = parent.lifecycle();
        let blocks = parse_markdown_blocks(markdown);

        let iw = 380;
        let ih = if scrollable { 220 } else { 80 };
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(MarkdownState {
            widget_id,
            raw: markdown.to_string(),
            blocks,
            scrollable,
            scroll_y: 0,
            content_h: ih,
        }));

        let mut lc = LayoutConstraints::new(iw, ih, scrollable, true);
        if !scrollable {
            let st_hfw = Rc::clone(&state);
            lc.height_for_width = Some(Rc::new(move |avail_w: i32| {
                let pal = runtime::current_theme_unchecked();
                let st = st_hfw.borrow();
                measure_or_draw_markdown(&st.blocks, 0, 0, avail_w.max(64), &pal, false)
            }));
        }
        let constraints = Rc::new(RefCell::new(lc));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 8 || wh <= 8 {
                return;
            }
            primitives::draw_rounded_box(
                wx,
                wy,
                ww,
                wh,
                palette.radius_medium,
                palette.card,
                Some(palette.border),
            );

            let (blocks, is_scroll, scroll_y, content_h) = {
                let mut st = st_draw.borrow_mut();
                let reserve = if st.scrollable { 8 } else { 0 };
                let ch = measure_or_draw_markdown(&st.blocks, 0, 0, (ww - reserve).max(40), &palette, false);
                st.content_h = ch;
                let max_sy = (ch - wh).max(0);
                st.scroll_y = st.scroll_y.clamp(0, max_sy);
                (st.blocks.clone(), st.scrollable, st.scroll_y, ch)
            };

            let has_sb = is_scroll && content_h > wh;
            let text_area_w = (ww - if has_sb { 10 } else { 0 }).max(40);

            draw::push_clip(wx + 1, wy + 1, (ww - 2).max(1), (wh - 2).max(1));
            let _ = measure_or_draw_markdown(
                &blocks,
                wx,
                wy - scroll_y,
                text_area_w,
                &palette,
                true,
            );

            if has_sb && wh > 24 {
                let track_top = wy + 6;
                let track_h = (wh - 12).max(12);
                let ratio_vis = (f64::from(wh) / f64::from(content_h.max(1))).clamp(0.08, 1.0);
                let thumb_h = ((f64::from(track_h) * ratio_vis).round() as i32).clamp(18, track_h);
                let max_sy = (content_h - wh).max(1);
                let sr = (f64::from(scroll_y) / f64::from(max_sy)).clamp(0.0, 1.0);
                let thumb_y = track_top + ((f64::from(track_h - thumb_h) * sr).round() as i32);
                primitives::draw_rounded_box(
                    wx + ww - 8,
                    thumb_y,
                    5,
                    thumb_h,
                    2,
                    palette.muted_foreground,
                    None,
                );
            }
            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        fltk_widget.handle(move |w, ev| {
            if ev == FltkEvent::MouseWheel {
                let changed = {
                    let mut st = st_handle.borrow_mut();
                    if !st.scrollable {
                        return false;
                    }
                    let max_sy = (st.content_h - w.h()).max(0);
                    if max_sy <= 0 {
                        return false;
                    }
                    let dy = match runtime::ev_dy() {
                        app::MouseWheel::Down => 36,
                        app::MouseWheel::Up => -36,
                        _ => 0,
                    };
                    let next = (st.scroll_y + dy).clamp(0, max_sy);
                    let diff = next != st.scroll_y;
                    st.scroll_y = next;
                    diff
                };
                if changed {
                    request_widget_redraw(w);
                    return true;
                }
            }
            false
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    pub fn set_markdown<'py>(slf: Bound<'py, Self>, markdown: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let is_scroll = {
                let mut st = this.state.borrow_mut();
                st.raw = markdown.to_string();
                st.blocks = parse_markdown_blocks(markdown);
                st.scroll_y = 0;
                st.scrollable
            };
            if !is_scroll {
                this.parent.request_relayout();
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn append_markdown<'py>(
        slf: Bound<'py, Self>,
        chunk: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let is_scroll = {
                let mut st = this.state.borrow_mut();
                if !st.raw.is_empty() && !st.raw.ends_with('\n') {
                    st.raw.push('\n');
                }
                st.raw.push_str(chunk);
                st.blocks = parse_markdown_blocks(&st.raw);
                st.scroll_y = i32::MAX / 2;
                st.scrollable
            };
            if !is_scroll {
                this.parent.request_relayout();
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn stream_chunk<'py>(
        slf: Bound<'py, Self>,
        chunk: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let is_scroll = {
                let mut st = this.state.borrow_mut();
                st.raw.push_str(chunk);
                st.blocks = parse_markdown_blocks(&st.raw);
                st.scroll_y = i32::MAX / 2;
                st.scrollable
            };
            if !is_scroll {
                this.parent.request_relayout();
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn scroll_to_top<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().scroll_y = 0;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn scroll_to_bottom<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().scroll_y = i32::MAX / 2;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("MarkdownView width must be > 0, got {width}.")).into(),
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
            return Err(MfltkError::Layout(format!(
                "MarkdownView height must be > 0, got {height}."
            ))
            .into());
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
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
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
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn markdown(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().raw.clone())
    }

    #[getter]
    pub fn block_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().blocks.len())
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let w = &self.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}
