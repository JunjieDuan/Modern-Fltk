use crate::theme::RgbColor;
use fltk::draw;
use fltk::enums::{Align, Font};
use std::cell::Cell;
use std::f64::consts::FRAC_PI_2;

thread_local! {
    static CURRENT_SURFACE_BG: Cell<Option<RgbColor>> = const { Cell::new(None) };
}

/// Sets the active background color for anti-aliased edge blending inside custom draw blocks
/// (such as `DataGrid` cells or `Switch` tracks that clear via `draw_rect_fill`).
pub fn set_ambient_surface(surface: RgbColor) {
    CURRENT_SURFACE_BG.with(|c| c.set(Some(surface)));
}

fn ambient_surface_or_theme() -> RgbColor {
    CURRENT_SURFACE_BG.with(|c| {
        c.get()
            .unwrap_or_else(|| crate::runtime::current_theme_unchecked().card)
    })
}

/// Clamps corner radius so rounded rectangles stay geometrically valid at any logical widget size.
pub fn clamped_radius(w: i32, h: i32, radius: i32) -> i32 {
    if w <= 0 || h <= 0 || radius <= 0 {
        return 0;
    }
    radius.min(w / 2).min(h / 2)
}

/// Clears the widget bounding box with its parent surface color before drawing rounded corners,
/// and records `surface` for 4x4 supersampled anti-aliased corner blending.
pub fn clear_surface(x: i32, y: i32, w: i32, h: i32, surface: RgbColor) {
    set_ambient_surface(surface);
    if w <= 0 || h <= 0 {
        return;
    }
    draw::draw_rect_fill(x, y, w, h, surface.to_fltk());
}

#[inline]
fn point_in_rrect(px: f64, py: f64, w: f64, h: f64, r: f64) -> bool {
    if px < 0.0 || px > w || py < 0.0 || py > h {
        return false;
    }
    if r <= 0.0 {
        return true;
    }
    let cx = if px < r {
        r
    } else if px > w - r {
        w - r
    } else {
        return true;
    };
    let cy = if py < r {
        r
    } else if py > h - r {
        h - r
    } else {
        return true;
    };
    let dx = px - cx;
    let dy = py - cy;
    (dx * dx + dy * dy) <= r * r
}

#[inline]
fn lerp_rgb(bg: RgbColor, fg: RgbColor, weight_fg: f64) -> RgbColor {
    let t = weight_fg.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (f64::from(a) * (1.0 - t) + f64::from(b) * t).round().clamp(0.0, 255.0) as u8;
    RgbColor::new(mix(bg.r, fg.r), mix(bg.g, fg.g), mix(bg.b, fg.b))
}

/// Renders a 4x4 supersampled (16-tap MSAA) anti-aliased rounded rectangle / capsule / circle
/// with an optional concentric border of `border_thickness` pixels (`0.0` for fill-only),
/// blending only the `r x r` corner quadrants smoothly against `outer_bg` while batching
/// all straight interior spans as fast native `draw_rect_fill` calls.
#[allow(clippy::too_many_arguments)]
pub fn draw_aa_rounded_box_with_bg(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    fill: RgbColor,
    border: Option<(RgbColor, i32)>,
    outer_bg: RgbColor,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let r = clamped_radius(w, h, radius);
    let (has_border, b_col, bt) = match border {
        Some((bc, t)) if t > 0 => (true, bc, t.min(w / 2).min(h / 2).max(1)),
        _ => (false, fill, 0),
    };

    if r <= 0 {
        if has_border {
            draw::draw_rect_fill(x, y, w, h, b_col.to_fltk());
            if w > bt * 2 && h > bt * 2 {
                draw::draw_rect_fill(x + bt, y + bt, w - bt * 2, h - bt * 2, fill.to_fltk());
            }
        } else {
            draw::draw_rect_fill(x, y, w, h, fill.to_fltk());
        }
        return;
    }

    let wf = f64::from(w);
    let hf = f64::from(h);
    let rf = f64::from(r);
    let btf = f64::from(bt);
    let inner_w = (wf - 2.0 * btf).max(0.0);
    let inner_h = (hf - 2.0 * btf).max(0.0);
    let inner_r = (rf - btf).max(0.0);
    let offsets = [0.125_f64, 0.375, 0.625, 0.875];

    // 1. Fast solid horizontal bridge between left/right rounded corners across top & bottom bands
    let mid_w = w - r * 2;
    if mid_w > 0 {
        if has_border {
            let top_b = bt.min(r);
            draw::draw_rect_fill(x + r, y, mid_w, top_b, b_col.to_fltk());
            draw::draw_rect_fill(x + r, y + h - top_b, mid_w, top_b, b_col.to_fltk());
            if r > bt {
                draw::draw_rect_fill(x + r, y + bt, mid_w, r - bt, fill.to_fltk());
                draw::draw_rect_fill(x + r, y + h - r, mid_w, r - bt, fill.to_fltk());
            }
        } else {
            draw::draw_rect_fill(x + r, y, mid_w, r, fill.to_fltk());
            if h > r {
                let bot_band = r.min(h - r);
                if bot_band > 0 {
                    draw::draw_rect_fill(x + r, y + h - bot_band, mid_w, bot_band, fill.to_fltk());
                }
            }
        }
    }

    // 2. Fast solid vertical middle section `(y + r) .. (y + h - r)`
    let mid_h = h - r * 2;
    if mid_h > 0 {
        if has_border {
            draw::draw_rect_fill(x, y + r, bt, mid_h, b_col.to_fltk());
            draw::draw_rect_fill(x + w - bt, y + r, bt, mid_h, b_col.to_fltk());
            if w > bt * 2 {
                draw::draw_rect_fill(x + bt, y + r, w - bt * 2, mid_h, fill.to_fltk());
            }
        } else {
            draw::draw_rect_fill(x, y + r, w, mid_h, fill.to_fltk());
        }
    }

    // 3. 4x4 supersampled anti-aliased corner quadrants (symmetric across all 4 corners!)
    let bot_rows = r.min(h - r).max(0);
    let right_cols = r.min(w - r).max(0);

    for iy in 0..r {
        for ix in 0..r {
            let mut n_outer = 0u32;
            let mut n_inner = 0u32;
            for &sy in &offsets {
                let py = f64::from(iy) + sy;
                for &sx in &offsets {
                    let px = f64::from(ix) + sx;
                    if point_in_rrect(px, py, wf, hf, rf) {
                        n_outer += 1;
                        if has_border
                            && inner_w > 0.0
                            && inner_h > 0.0
                            && point_in_rrect(px - btf, py - btf, inner_w, inner_h, inner_r)
                        {
                            n_inner += 1;
                        }
                    }
                }
            }

            if n_outer == 0 {
                continue;
            }

            let px_col = if !has_border {
                if n_outer == 16 {
                    fill
                } else {
                    lerp_rgb(outer_bg, fill, f64::from(n_outer) / 16.0)
                }
            } else if n_inner == 16 {
                fill
            } else if n_outer == 16 && n_inner == 0 {
                b_col
            } else {
                let w_fill = f64::from(n_inner) / 16.0;
                let w_border = f64::from(n_outer - n_inner) / 16.0;
                let w_bg = 1.0 - (w_fill + w_border);
                let rr = (f64::from(outer_bg.r) * w_bg
                    + f64::from(b_col.r) * w_border
                    + f64::from(fill.r) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let gg = (f64::from(outer_bg.g) * w_bg
                    + f64::from(b_col.g) * w_border
                    + f64::from(fill.g) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let bb = (f64::from(outer_bg.b) * w_bg
                    + f64::from(b_col.b) * w_border
                    + f64::from(fill.b) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                RgbColor::new(rr, gg, bb)
            };

            let fl_c = px_col.to_fltk();
            // Top-Left
            draw::draw_rect_fill(x + ix, y + iy, 1, 1, fl_c);
            // Top-Right (mirror horizontally when ix falls within right_cols)
            let rx_mir = w - 1 - ix;
            if rx_mir >= r && ix < right_cols {
                draw::draw_rect_fill(x + rx_mir, y + iy, 1, 1, fl_c);
            }
            // Bottom-Left & Bottom-Right
            let by_mir = h - 1 - iy;
            if by_mir >= r && iy < bot_rows {
                draw::draw_rect_fill(x + ix, y + by_mir, 1, 1, fl_c);
                if rx_mir >= r && ix < right_cols {
                    draw::draw_rect_fill(x + rx_mir, y + by_mir, 1, 1, fl_c);
                }
            }
        }
    }
}

/// Fills a smooth 4x4 supersampled anti-aliased rounded rectangle or capsule pill.
pub fn fill_smooth_rounded_rect(x: i32, y: i32, w: i32, h: i32, radius: i32, color: RgbColor) {
    draw_aa_rounded_box_with_bg(
        x,
        y,
        w,
        h,
        radius,
        color,
        None,
        ambient_surface_or_theme(),
    );
}

/// Strokes a smooth rounded rectangle outline without filling the interior (used for focus rings
/// and border-only `Canvas.rounded_rect` calls).
pub fn stroke_smooth_rounded_rect(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    thickness: i32,
    color: RgbColor,
) {
    if w <= 1 || h <= 1 {
        return;
    }
    let r = clamped_radius(w, h, radius);
    let lw = thickness.clamp(1, 16);
    draw::set_draw_color(color.to_fltk());
    if r <= 0 {
        draw::set_line_style(draw::LineStyle::Solid, lw);
        draw::draw_rect(x, y, w, h);
        draw::set_line_style(draw::LineStyle::Solid, 0);
        return;
    }

    draw::set_line_style(
        draw::LineStyle::Solid | draw::LineStyle::CapRound | draw::LineStyle::JoinRound,
        lw,
    );
    draw::begin_loop();
    let rf = f64::from(r);
    let left = f64::from(x);
    let top = f64::from(y);
    let right = f64::from(x + w - 1);
    let bottom = f64::from(y + h - 1);
    let steps = 10usize;

    // Top-right (270° -> 360° in screen coords where +Y is down: center (right - r, top + r))
    for i in 0..=steps {
        let a = -FRAC_PI_2 + (FRAC_PI_2 * (i as f64) / (steps as f64));
        draw::vertex(right - rf + rf * a.cos(), top + rf + rf * a.sin());
    }
    // Bottom-right (0° -> 90°)
    for i in 0..=steps {
        let a = FRAC_PI_2 * (i as f64) / (steps as f64);
        draw::vertex(right - rf + rf * a.cos(), bottom - rf + rf * a.sin());
    }
    // Bottom-left (90° -> 180°)
    for i in 0..=steps {
        let a = FRAC_PI_2 + (FRAC_PI_2 * (i as f64) / (steps as f64));
        draw::vertex(left + rf + rf * a.cos(), bottom - rf + rf * a.sin());
    }
    // Top-left (180° -> 270°)
    for i in 0..=steps {
        let a = std::f64::consts::PI + (FRAC_PI_2 * (i as f64) / (steps as f64));
        draw::vertex(left + rf + rf * a.cos(), top + rf + rf * a.sin());
    }
    draw::end_loop();
    draw::set_line_style(draw::LineStyle::Solid, 0);
}

/// Draws a filled rounded rectangle with an optional crisp 1px concentric anti-aliased border.
pub fn draw_rounded_box(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    fill: RgbColor,
    border: Option<RgbColor>,
) {
    let outer = ambient_surface_or_theme();
    draw_aa_rounded_box_with_bg(
        x,
        y,
        w,
        h,
        radius,
        fill,
        border.map(|bc| (bc, 1)),
        outer,
    );
}

/// Draws an elevated rounded rectangle with an optional 1px bottom shadow approximation
/// (since FLTK 2D draw has no CSS blur compositor) followed by the main fill and 1px border.
#[allow(clippy::too_many_arguments)]
pub fn draw_elevated_rounded_box(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    fill: RgbColor,
    border: Option<RgbColor>,
    shadow: Option<RgbColor>,
) {
    if w <= 0 || h <= 2 {
        draw_rounded_box(x, y, w, h, radius, fill, border);
        return;
    }
    let outer = ambient_surface_or_theme();
    if let Some(sh) = shadow {
        let r = clamped_radius(w, h - 1, radius);
        draw_aa_rounded_box_with_bg(x, y + 1, w, h - 1, r, sh, None, outer);
        draw_aa_rounded_box_with_bg(
            x,
            y,
            w,
            h - 1,
            radius,
            fill,
            border.map(|bc| (bc, 1)),
            outer,
        );
    } else {
        draw_aa_rounded_box_with_bg(
            x,
            y,
            w,
            h,
            radius,
            fill,
            border.map(|bc| (bc, 1)),
            outer,
        );
    }
}

/// Draws a smooth 4x4 supersampled 2px focus ring aligned concentrically over the outer widget bounds,
/// blending BOTH the outer arc against `ambient_surface` AND the inner arc against `inner_fill`!
pub fn draw_focus_ring_with_fill(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    ring_color: RgbColor,
    inner_fill: RgbColor,
) {
    if w <= 4 || h <= 4 {
        return;
    }
    let r = clamped_radius(w, h, radius);
    let wf = f64::from(w);
    let hf = f64::from(h);
    let rf = f64::from(r);
    let btf = 2.0_f64;
    let inner_w = (wf - 4.0).max(0.0);
    let inner_h = (hf - 4.0).max(0.0);
    let inner_r = (rf - btf).max(0.0);
    let outer = ambient_surface_or_theme();
    let ring_fl = ring_color.to_fltk();

    let mid_w = w - r * 2;
    if mid_w > 0 {
        draw::draw_rect_fill(x + r, y, mid_w, 2, ring_fl);
        draw::draw_rect_fill(x + r, y + h - 2, mid_w, 2, ring_fl);
    }
    let mid_h = h - r * 2;
    if mid_h > 0 {
        draw::draw_rect_fill(x, y + r, 2, mid_h, ring_fl);
        draw::draw_rect_fill(x + w - 2, y + r, 2, mid_h, ring_fl);
    }
    if r <= 0 {
        return;
    }

    let offsets = [0.125_f64, 0.375, 0.625, 0.875];
    let bot_rows = r.min(h - r).max(0);
    let right_cols = r.min(w - r).max(0);

    for iy in 0..r {
        for ix in 0..r {
            let mut n_outer = 0u32;
            let mut n_inner = 0u32;
            for &sy in &offsets {
                let py = f64::from(iy) + sy;
                for &sx in &offsets {
                    let px = f64::from(ix) + sx;
                    if point_in_rrect(px, py, wf, hf, rf) {
                        n_outer += 1;
                        if inner_w > 0.0
                            && inner_h > 0.0
                            && point_in_rrect(px - btf, py - btf, inner_w, inner_h, inner_r)
                        {
                            n_inner += 1;
                        }
                    }
                }
            }
            let n_ring = n_outer - n_inner;
            if n_ring == 0 {
                continue;
            }
            let w_fill = f64::from(n_inner) / 16.0;
            let w_ring = f64::from(n_ring) / 16.0;
            let w_bg = 1.0 - (w_fill + w_ring);
            let col = RgbColor::new(
                (f64::from(outer.r) * w_bg
                    + f64::from(ring_color.r) * w_ring
                    + f64::from(inner_fill.r) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(outer.g) * w_bg
                    + f64::from(ring_color.g) * w_ring
                    + f64::from(inner_fill.g) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(outer.b) * w_bg
                    + f64::from(ring_color.b) * w_ring
                    + f64::from(inner_fill.b) * w_fill)
                    .round()
                    .clamp(0.0, 255.0) as u8,
            );
            let fc = col.to_fltk();
            draw::draw_rect_fill(x + ix, y + iy, 1, 1, fc);
            let rx_mir = w - 1 - ix;
            if rx_mir >= r && ix < right_cols {
                draw::draw_rect_fill(x + rx_mir, y + iy, 1, 1, fc);
            }
            let by_mir = h - 1 - iy;
            if by_mir >= r && iy < bot_rows {
                draw::draw_rect_fill(x + ix, y + by_mir, 1, 1, fc);
                if rx_mir >= r && ix < right_cols {
                    draw::draw_rect_fill(x + rx_mir, y + by_mir, 1, 1, fc);
                }
            }
        }
    }
}

/// Draws a smooth 4x4 supersampled 2px focus ring aligned concentrically to the outer widget bounds.
pub fn draw_focus_ring(x: i32, y: i32, w: i32, h: i32, radius: i32, ring_color: RgbColor) {
    let inner_fill = crate::runtime::current_theme_unchecked().input_bg;
    draw_focus_ring_with_fill(x, y, w, h, radius, ring_color, inner_fill);
}

/// Draws aligned label text inside the given logical box.
#[allow(clippy::too_many_arguments)]
pub fn draw_label_text(
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: Font,
    font_size: i32,
    color: RgbColor,
    align: Align,
) {
    if w <= 0 || h <= 0 || text.is_empty() {
        return;
    }
    draw::set_font(font, font_size);
    draw::set_draw_color(color.to_fltk());
    draw::draw_text2(text, x, y, w, h, align);
}

/// Draws a 4x4 supersampled anti-aliased circular disc with an optional smooth concentric ring border!
pub fn draw_circle_disc(
    x: i32,
    y: i32,
    diameter: i32,
    fill: RgbColor,
    border: Option<(RgbColor, i32)>,
) {
    if diameter <= 0 {
        return;
    }
    let outer = ambient_surface_or_theme();
    let df = f64::from(diameter);
    let rad = df * 0.5;
    let (has_border, b_col, btf) = match border {
        Some((bc, t)) if t > 0 => (true, bc, f64::from(t.clamp(1, (diameter / 2).max(1)))),
        _ => (false, fill, 0.0),
    };
    let inner_rad = (rad - btf).max(0.0);
    let rad_sq = rad * rad;
    let inner_sq = inner_rad * inner_rad;
    let offsets = [0.125_f64, 0.375, 0.625, 0.875];

    for iy in 0..diameter {
        for ix in 0..diameter {
            let mut n_outer = 0u32;
            let mut n_inner = 0u32;
            for &sy in &offsets {
                let dy = (f64::from(iy) + sy) - rad;
                let dy2 = dy * dy;
                for &sx in &offsets {
                    let dx = (f64::from(ix) + sx) - rad;
                    let d2 = dx * dx + dy2;
                    if d2 <= rad_sq {
                        n_outer += 1;
                        if has_border && inner_rad > 0.0 && d2 <= inner_sq {
                            n_inner += 1;
                        }
                    }
                }
            }
            if n_outer == 0 {
                continue;
            }
            let px_col = if !has_border {
                if n_outer == 16 {
                    fill
                } else {
                    lerp_rgb(outer, fill, f64::from(n_outer) / 16.0)
                }
            } else if n_inner == 16 {
                fill
            } else if n_outer == 16 && n_inner == 0 {
                b_col
            } else {
                let wf = f64::from(n_inner) / 16.0;
                let wb = f64::from(n_outer - n_inner) / 16.0;
                let wbg = 1.0 - (wf + wb);
                RgbColor::new(
                    (f64::from(outer.r) * wbg + f64::from(b_col.r) * wb + f64::from(fill.r) * wf)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f64::from(outer.g) * wbg + f64::from(b_col.g) * wb + f64::from(fill.g) * wf)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f64::from(outer.b) * wbg + f64::from(b_col.b) * wb + f64::from(fill.b) * wf)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                )
            };
            draw::draw_rect_fill(x + ix, y + iy, 1, 1, px_col.to_fltk());
        }
    }
}

/// Draws an anti-aliased line segment of `width` logical pixels blended against `ambient_surface_or_theme()`.
pub fn draw_aa_segment(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    width: f64,
    color: RgbColor,
    bg: RgbColor,
) {
    let half_w = (width * 0.5).max(0.5);
    let pad = half_w.ceil() as i32 + 1;
    let min_x = x0.min(x1).floor() as i32 - pad;
    let max_x = x0.max(x1).ceil() as i32 + pad;
    let min_y = y0.min(y1).floor() as i32 - pad;
    let max_y = y0.max(y1).ceil() as i32 + pad;
    let vx = x1 - x0;
    let vy = y1 - y0;
    let len_sq = vx * vx + vy * vy;

    for py in min_y..=max_y {
        let cy = f64::from(py) + 0.5;
        for px in min_x..=max_x {
            let cx = f64::from(px) + 0.5;
            let dist = if len_sq <= 1e-6 {
                ((cx - x0).powi(2) + (cy - y0).powi(2)).sqrt()
            } else {
                let t = (((cx - x0) * vx + (cy - y0) * vy) / len_sq).clamp(0.0, 1.0);
                let proj_x = x0 + t * vx;
                let proj_y = y0 + t * vy;
                ((cx - proj_x).powi(2) + (cy - proj_y).powi(2)).sqrt()
            };
            let cov = (half_w + 0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.02 {
                let c = lerp_rgb(bg, color, cov);
                draw::draw_rect_fill(px, py, 1, 1, c.to_fltk());
            }
        }
    }
}

/// Draws a crisp upward (`^`) or downward (`v`) anti-aliased sort indicator arrow for Table headers.
pub fn draw_sort_arrow(cx: i32, cy: i32, ascending: bool, color: RgbColor) {
    let bg = ambient_surface_or_theme();
    let hw = 4.0;
    let cxf = f64::from(cx);
    let cyf = f64::from(cy);
    if ascending {
        draw_aa_segment(cxf - hw, cyf + 2.0, cxf, cyf - 2.0, 1.8, color, bg);
        draw_aa_segment(cxf, cyf - 2.0, cxf + hw, cyf + 2.0, 1.8, color, bg);
    } else {
        draw_aa_segment(cxf - hw, cyf - 2.0, cxf, cyf + 2.0, 1.8, color, bg);
        draw_aa_segment(cxf, cyf + 2.0, cxf + hw, cyf - 2.0, 1.8, color, bg);
    }
}

/// Draws a crisp anti-aliased checkmark inside a square indicator box.
pub fn draw_checkmark(box_x: i32, box_y: i32, box_size: i32, color: RgbColor) {
    if box_size < 8 {
        return;
    }
    let bg = crate::runtime::current_theme_unchecked().primary;
    let x1 = f64::from(box_x) + f64::from(box_size) * 0.24;
    let y1 = f64::from(box_y) + f64::from(box_size) * 0.52;
    let x2 = f64::from(box_x) + f64::from(box_size) * 0.44;
    let y2 = f64::from(box_y) + f64::from(box_size) * 0.72;
    let x3 = f64::from(box_x) + f64::from(box_size) * 0.78;
    let y3 = f64::from(box_y) + f64::from(box_size) * 0.30;
    draw_aa_segment(x1, y1, x2, y2, 1.9, color, bg);
    draw_aa_segment(x2, y2, x3, y3, 1.9, color, bg);
}

/// Draws a clean anti-aliased downward chevron arrow for Select/Dropdown indicators.
pub fn draw_chevron_down(cx: i32, cy: i32, half_w: i32, color: RgbColor) {
    let bg = ambient_surface_or_theme();
    let cxf = f64::from(cx);
    let cyf = f64::from(cy);
    let hw = f64::from(half_w);
    draw_aa_segment(cxf - hw, cyf - hw * 0.5, cxf, cyf + hw * 0.5, 1.7, color, bg);
    draw_aa_segment(cxf, cyf + hw * 0.5, cxf + hw, cyf - hw * 0.5, 1.7, color, bg);
}

/// Draws a clean anti-aliased upward chevron arrow.
pub fn draw_chevron_up(cx: i32, cy: i32, half_w: i32, color: RgbColor) {
    let bg = ambient_surface_or_theme();
    let cxf = f64::from(cx);
    let cyf = f64::from(cy);
    let hw = f64::from(half_w);
    draw_aa_segment(cxf - hw, cyf + hw * 0.5, cxf, cyf - hw * 0.5, 1.7, color, bg);
    draw_aa_segment(cxf, cyf - hw * 0.5, cxf + hw, cyf + hw * 0.5, 1.7, color, bg);
}

/// Draws a clean anti-aliased rightward chevron arrow (`>`) for collapsed Accordion headers and Calendar nav.
pub fn draw_chevron_right(cx: i32, cy: i32, half_h: i32, color: RgbColor) {
    let bg = ambient_surface_or_theme();
    let cxf = f64::from(cx);
    let cyf = f64::from(cy);
    let hh = f64::from(half_h);
    draw_aa_segment(cxf - hh * 0.5, cyf - hh, cxf + hh * 0.5, cyf, 1.7, color, bg);
    draw_aa_segment(cxf + hh * 0.5, cyf, cxf - hh * 0.5, cyf + hh, 1.7, color, bg);
}

/// Draws a clean anti-aliased leftward chevron arrow (`<`) for Calendar month navigation.
pub fn draw_chevron_left(cx: i32, cy: i32, half_h: i32, color: RgbColor) {
    let bg = ambient_surface_or_theme();
    let cxf = f64::from(cx);
    let cyf = f64::from(cy);
    let hh = f64::from(half_h);
    draw_aa_segment(cxf + hh * 0.5, cyf - hh, cxf - hh * 0.5, cyf, 1.7, color, bg);
    draw_aa_segment(cxf - hh * 0.5, cyf, cxf + hh * 0.5, cyf + hh, 1.7, color, bg);
}

/// Paints a sleek arrowless rounded-capsule scrollbar over an `fltk::valuator::Scrollbar` region,
/// matching C++ `Fl_Scrollbar`'s exact drag track geometry while erasing classic arrow buttons.
pub fn paint_capsule_scrollbar(
    sb: &fltk::valuator::Scrollbar,
    horizontal: bool,
    surface: RgbColor,
    thumb: RgbColor,
    thumb_active: RgbColor,
) {
    use fltk::prelude::*;
    if !sb.visible() {
        return;
    }
    let bx = sb.x();
    let by = sb.y();
    let bw = sb.w();
    let bh = sb.h();
    if bw <= 0 || bh <= 0 {
        return;
    }

    clear_surface(bx, by, bw, bh, surface);

    let mx = fltk::app::event_x();
    let my = fltk::app::event_y();
    let pointer_over = mx >= bx && mx <= bx + bw && my >= by && my <= by + bh;
    let thumb_col = if pointer_over { thumb_active } else { thumb };

    let slider_sz = f64::from(sb.slider_size()).clamp(0.05, 1.0);
    if slider_sz >= 0.999 {
        return;
    }
    let span = sb.maximum() - sb.minimum();
    let ratio = if span.abs() > f64::EPSILON {
        ((sb.value() - sb.minimum()) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };

    if horizontal {
        let (track_x, track_w) = if bw >= 3 * bh {
            (bx + bh, bw - 2 * bh)
        } else {
            (bx + 2, (bw - 4).max(4))
        };
        if track_w <= 4 {
            return;
        }
        let min_thumb = (bh / 2 + 1).min(track_w);
        let thumb_w = (((slider_sz * (track_w as f64)) + 0.5) as i32)
            .max(min_thumb)
            .min(track_w);
        let thumb_x = track_x + ((ratio * ((track_w - thumb_w) as f64)) + 0.5) as i32;
        let pill_h = (bh - 4).clamp(4, 8);
        let pill_y = by + (bh - pill_h) / 2;
        draw_rounded_box(thumb_x, pill_y, thumb_w, pill_h, pill_h / 2, thumb_col, None);
    } else {
        let (track_y, track_h) = if bh >= 3 * bw {
            (by + bw, bh - 2 * bw)
        } else {
            (by + 2, (bh - 4).max(4))
        };
        if track_h <= 4 {
            return;
        }
        let min_thumb = (bw / 2 + 1).min(track_h);
        let thumb_h = (((slider_sz * (track_h as f64)) + 0.5) as i32)
            .max(min_thumb)
            .min(track_h);
        let thumb_y = track_y + ((ratio * ((track_h - thumb_h) as f64)) + 0.5) as i32;
        let pill_w = (bw - 4).clamp(4, 8);
        let pill_x = bx + (bw - pill_w) / 2;
        draw_rounded_box(pill_x, thumb_y, pill_w, thumb_h, pill_w / 2, thumb_col, None);
    }
}

/// Paints both vertical and horizontal arrowless capsule scrollbars (plus their corner intersection).
pub fn paint_capsule_scrollbar_pair(
    vbar: &fltk::valuator::Scrollbar,
    hbar: &fltk::valuator::Scrollbar,
    surface: RgbColor,
    thumb: RgbColor,
    thumb_active: RgbColor,
) {
    use fltk::prelude::*;
    paint_capsule_scrollbar(vbar, false, surface, thumb, thumb_active);
    paint_capsule_scrollbar(hbar, true, surface, thumb, thumb_active);
    if vbar.visible() && hbar.visible() {
        clear_surface(vbar.x(), hbar.y(), vbar.w(), hbar.h(), surface);
    }
}

/// Draws a crisp `+` or `-` glyph centered at `(cx, cy)`.
pub fn draw_plus_minus(cx: i32, cy: i32, half_len: i32, is_plus: bool, color: RgbColor) {
    draw::set_draw_color(color.to_fltk());
    draw::set_line_style(draw::LineStyle::Solid, 2);
    draw::draw_line(cx - half_len, cy, cx + half_len, cy);
    if is_plus {
        draw::draw_line(cx, cy - half_len, cx, cy + half_len);
    }
    draw::set_line_style(draw::LineStyle::Solid, 0);
}
