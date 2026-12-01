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

/// Returns the currently active ambient surface color for anti-aliased edge blending.
pub fn current_ambient_surface() -> RgbColor {
    ambient_surface_or_theme()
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

#[inline]
fn dist_point_to_segment(px: f64, py: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    let vx = x1 - x0;
    let vy = y1 - y0;
    let len_sq = vx * vx + vy * vy;
    if len_sq <= 1e-8 {
        ((px - x0).powi(2) + (py - y0).powi(2)).sqrt()
    } else {
        let t = (((px - x0) * vx + (py - y0) * vy) / len_sq).clamp(0.0, 1.0);
        let qx = x0 + t * vx;
        let qy = y0 + t * vy;
        ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
    }
}

/// Offscreen RGB8 compositor for silky-smooth anti-aliased charts, sparklines, and multi-layer graphics.
/// Blits in a single `fltk::draw::draw_image` call with zero GDI staircase jaggies or joint artifacts.
pub struct AaRaster {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub buf: Vec<u8>,
}

impl AaRaster {
    pub fn new(x: i32, y: i32, w: i32, h: i32, bg: RgbColor) -> Self {
        let cap = (w.max(0) as usize) * (h.max(0) as usize) * 3;
        let mut buf = vec![0u8; cap];
        for chunk in buf.chunks_exact_mut(3) {
            chunk[0] = bg.r;
            chunk[1] = bg.g;
            chunk[2] = bg.b;
        }
        Self {
            x,
            y,
            w: w.max(0),
            h: h.max(0),
            buf,
        }
    }

    #[inline]
    pub fn blend_px(&mut self, lx: i32, ly: i32, col: RgbColor, alpha: f64) {
        if lx < 0 || lx >= self.w || ly < 0 || ly >= self.h {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        if a <= 0.004 {
            return;
        }
        let idx = ((ly as usize) * (self.w as usize) + (lx as usize)) * 3;
        if a >= 0.996 {
            self.buf[idx] = col.r;
            self.buf[idx + 1] = col.g;
            self.buf[idx + 2] = col.b;
            return;
        }
        let inv = 1.0 - a;
        self.buf[idx] = (f64::from(self.buf[idx]) * inv + f64::from(col.r) * a)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.buf[idx + 1] = (f64::from(self.buf[idx + 1]) * inv + f64::from(col.g) * a)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.buf[idx + 2] = (f64::from(self.buf[idx + 2]) * inv + f64::from(col.b) * a)
            .round()
            .clamp(0.0, 255.0) as u8;
    }

    pub fn draw_hline(&mut self, lx0: i32, lx1: i32, ly: i32, col: RgbColor, alpha: f64) {
        if ly < 0 || ly >= self.h {
            return;
        }
        let s = lx0.min(lx1).max(0);
        let e = lx0.max(lx1).min(self.w - 1);
        for lx in s..=e {
            self.blend_px(lx, ly, col, alpha);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_vline_dashed(
        &mut self,
        lx: i32,
        ly0: i32,
        ly1: i32,
        dash_on: i32,
        dash_off: i32,
        col: RgbColor,
        alpha: f64,
    ) {
        if lx < 0 || lx >= self.w {
            return;
        }
        let s = ly0.min(ly1).max(0);
        let e = ly0.max(ly1).min(self.h - 1);
        let period = (dash_on + dash_off).max(2);
        for ly in s..=e {
            if (ly - s) % period < dash_on {
                self.blend_px(lx, ly, col, alpha);
            }
        }
    }

    /// Renders a smooth vertical-gradient translucent area under a piecewise-linear series `pts` (in local coordinates).
    pub fn draw_gradient_area(
        &mut self,
        pts: &[(f64, f64)],
        base_y: f64,
        col: RgbColor,
        top_alpha: f64,
        bot_alpha: f64,
    ) {
        if pts.len() < 2 || self.w <= 0 || self.h <= 0 {
            return;
        }
        let by_i = (base_y.round() as i32).clamp(0, self.h - 1);
        let mut seg_idx = 0usize;

        for lx in 0..self.w {
            let xf = f64::from(lx) + 0.5;
            if xf < pts[0].0 || xf > pts[pts.len() - 1].0 {
                continue;
            }
            while seg_idx + 2 < pts.len() && xf > pts[seg_idx + 1].0 {
                seg_idx += 1;
            }
            let (x0, y0) = pts[seg_idx];
            let (x1, y1) = pts[seg_idx + 1];
            let y_curve = if (x1 - x0).abs() <= 1e-6 {
                y0.min(y1)
            } else {
                let t = ((xf - x0) / (x1 - x0)).clamp(0.0, 1.0);
                y0 + t * (y1 - y0)
            };
            let top_i = y_curve.floor() as i32;
            let span_h = (base_y - y_curve).max(1.0);
            for ly in top_i.max(0)..=by_i {
                let yf = f64::from(ly) + 0.5;
                let edge_cov = (yf - y_curve + 0.5).clamp(0.0, 1.0);
                if edge_cov <= 0.0 {
                    continue;
                }
                let v_t = ((yf - y_curve) / span_h).clamp(0.0, 1.0);
                let grad_a = top_alpha + (bot_alpha - top_alpha) * v_t;
                self.blend_px(lx, ly, col, grad_a * edge_cov);
            }
        }
    }

    /// Renders a continuous, joint-free SDF anti-aliased polyline onto this raster (local coordinates).
    pub fn draw_polyline_aa(
        &mut self,
        pts: &[(f64, f64)],
        width: f64,
        col: RgbColor,
        closed: bool,
    ) {
        if pts.len() < 2 || self.w <= 0 || self.h <= 0 {
            return;
        }
        let half_w = (width * 0.5).max(0.5);
        let pad = half_w.ceil() as i32 + 2;

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for &(px, py) in pts {
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }

        let x0 = (min_x.floor() as i32 - pad).max(0);
        let x1 = (max_x.ceil() as i32 + pad).min(self.w - 1);
        let y0 = (min_y.floor() as i32 - pad).max(0);
        let y1 = (max_y.ceil() as i32 + pad).min(self.h - 1);

        let thresh = half_w + 1.0;
        for ly in y0..=y1 {
            let py = f64::from(ly) + 0.5;
            for lx in x0..=x1 {
                let px = f64::from(lx) + 0.5;
                let mut best_d = f64::INFINITY;
                for seg in pts.windows(2) {
                    let (sx0, sy0) = seg[0];
                    let (sx1, sy1) = seg[1];
                    if px < sx0.min(sx1) - thresh
                        || px > sx0.max(sx1) + thresh
                        || py < sy0.min(sy1) - thresh
                        || py > sy0.max(sy1) + thresh
                    {
                        continue;
                    }
                    let d = dist_point_to_segment(px, py, sx0, sy0, sx1, sy1);
                    if d < best_d {
                        best_d = d;
                    }
                }
                if closed && pts.len() >= 3 {
                    let (sx0, sy0) = pts[pts.len() - 1];
                    let (sx1, sy1) = pts[0];
                    let d = dist_point_to_segment(px, py, sx0, sy0, sx1, sy1);
                    if d < best_d {
                        best_d = d;
                    }
                }
                let cov = (half_w + 0.5 - best_d).clamp(0.0, 1.0);
                if cov > 0.01 {
                    self.blend_px(lx, ly, col, cov);
                }
            }
        }
    }

    /// Renders an anti-aliased circular disc with optional concentric border ring using true alpha-over blending.
    pub fn draw_disc_aa(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        fill: RgbColor,
        border: Option<(RgbColor, f64)>,
    ) {
        if radius <= 0.0 {
            return;
        }
        let pad = radius.ceil() as i32 + 2;
        let x0 = (cx.floor() as i32 - pad).max(0);
        let x1 = (cx.ceil() as i32 + pad).min(self.w - 1);
        let y0 = (cy.floor() as i32 - pad).max(0);
        let y1 = (cy.ceil() as i32 + pad).min(self.h - 1);
        let (has_b, b_col, bt) = match border {
            Some((bc, t)) if t > 0.0 => (true, bc, t.min(radius)),
            _ => (false, fill, 0.0),
        };
        let inner_r = (radius - bt).max(0.0);

        for ly in y0..=y1 {
            let dy = (f64::from(ly) + 0.5) - cy;
            for lx in x0..=x1 {
                let dx = (f64::from(lx) + 0.5) - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let outer_cov = (radius + 0.5 - d).clamp(0.0, 1.0);
                if outer_cov <= 0.005 {
                    continue;
                }
                if !has_b {
                    self.blend_px(lx, ly, fill, outer_cov);
                } else {
                    let inner_cov = (inner_r + 0.5 - d).clamp(0.0, 1.0);
                    let ring_col = lerp_rgb(b_col, fill, inner_cov);
                    self.blend_px(lx, ly, ring_col, outer_cov);
                }
            }
        }
    }

    pub fn blit(&self) {
        if self.w > 0 && self.h > 0 && !self.buf.is_empty() {
            let _ = draw::draw_image(
                &self.buf,
                self.x,
                self.y,
                self.w,
                self.h,
                fltk::enums::ColorDepth::Rgb8,
            );
        }
    }
}

/// Renders a multi-slice `DonutChart` (or solid pie chart when `hole_d <= 0`) using adaptive 4x4 (16-tap)
/// supersampling! Each slice is `(f0, f1, outer_radius, color)` where `f0..f1` is clockwise fraction `[0.0, 1.0]`
/// starting from 12-o'clock. Produces silky-smooth outer rims, inner cutouts, hover pop-outs, and seamless radial joints.
pub fn draw_aa_donut_ring(
    cx: i32,
    cy: i32,
    base_d: i32,
    hole_d: i32,
    bg: RgbColor,
    slices: &[(f64, f64, f64, RgbColor)],
) {
    if base_d <= 2 || slices.is_empty() {
        return;
    }
    let max_outer_r = slices
        .iter()
        .map(|s| s.2)
        .fold(f64::from(base_d) * 0.5, f64::max);
    let inner_r = (f64::from(hole_d.max(0)) * 0.5).max(0.0);
    let half_box = max_outer_r.ceil() as i32 + 2;
    let bx = cx - half_box;
    let by = cy - half_box;
    let bsz = half_box * 2;
    let mut raster = AaRaster::new(bx, by, bsz, bsz, bg);

    let cxf = f64::from(cx - bx);
    let cyf = f64::from(cy - by);
    let offsets = [0.125_f64, 0.375, 0.625, 0.875];
    let tau = std::f64::consts::TAU;
    let multi_slice = slices.len() > 1;

    let sample_point = |dx: f64, dy: f64| -> RgbColor {
        let d2 = dx * dx + dy * dy;
        if d2 < inner_r * inner_r || d2 > max_outer_r * max_outer_r {
            return bg;
        }
        let mut ang = dx.atan2(-dy);
        if ang < 0.0 {
            ang += tau;
        }
        let frac = (ang / tau).clamp(0.0, 0.999_999_9);
        for &(f0, f1, out_r, col) in slices {
            if frac >= f0 && frac <= f1 {
                if d2 <= out_r * out_r {
                    return col;
                }
                return bg;
            }
        }
        if let Some(&(_, _, out_r, col)) = slices.last() {
            if d2 <= out_r * out_r {
                return col;
            }
        }
        bg
    };

    for ly in 0..bsz {
        let py0 = f64::from(ly) - cyf;
        for lx in 0..bsz {
            let px0 = f64::from(lx) - cxf;
            let d_center = ((px0 + 0.5).powi(2) + (py0 + 0.5).powi(2)).sqrt();
            if d_center > max_outer_r + 1.1 || (inner_r > 1.2 && d_center < inner_r - 1.1) {
                continue;
            }

            // Fast interior check when far from inner/outer circles and radial seams
            let mut fast_col: Option<RgbColor> = None;
            if d_center >= inner_r + 1.1 {
                let mut ang = (px0 + 0.5).atan2(-(py0 + 0.5));
                if ang < 0.0 {
                    ang += tau;
                }
                let frac = (ang / tau).clamp(0.0, 0.999_999_9);
                for &(f0, f1, out_r, col) in slices {
                    if frac >= f0 && frac <= f1 {
                        if d_center <= out_r - 1.1 {
                            let near_seam = if multi_slice {
                                let d0 = (frac - f0).abs().min(1.0 - (frac - f0).abs()) * tau * d_center;
                                let d1 = (f1 - frac).abs().min(1.0 - (f1 - frac).abs()) * tau * d_center;
                                d0 < 1.3 || d1 < 1.3
                            } else {
                                false
                            };
                            if !near_seam {
                                fast_col = Some(col);
                            }
                        }
                        break;
                    }
                }
            }

            let out_rgb = if let Some(solid) = fast_col {
                solid
            } else {
                let mut r_acc = 0u32;
                let mut g_acc = 0u32;
                let mut b_acc = 0u32;
                for &sy in &offsets {
                    let dy = py0 + sy;
                    for &sx in &offsets {
                        let c = sample_point(px0 + sx, dy);
                        r_acc += u32::from(c.r);
                        g_acc += u32::from(c.g);
                        b_acc += u32::from(c.b);
                    }
                }
                RgbColor::new(
                    ((r_acc + 8) / 16) as u8,
                    ((g_acc + 8) / 16) as u8,
                    ((b_acc + 8) / 16) as u8,
                )
            };

            let idx = ((ly as usize) * (bsz as usize) + (lx as usize)) * 3;
            raster.buf[idx] = out_rgb.r;
            raster.buf[idx + 1] = out_rgb.g;
            raster.buf[idx + 2] = out_rgb.b;
        }
    }

    raster.blit();
}

/// Renders one or more concentric round-cap thick circular arc layers using analytical Signed Distance Fields!
/// Angles `(start_deg_ccw, sweep_deg_ccw, color)` use standard math CCW degrees (`0°` = 3-o'clock, `90°` = 12-o'clock,
/// `210°` = 8-o'clock, `-30°` = 4-o'clock). Ideal for `Gauge`, `Spinner`, and stroke-only circular rings.
pub fn draw_aa_arc_layers(
    cx: f64,
    cy: f64,
    mid_r: f64,
    thickness: f64,
    bg: RgbColor,
    layers: &[(f64, f64, RgbColor)],
) {
    if mid_r <= 0.5 || thickness <= 0.2 || layers.is_empty() {
        return;
    }
    let half_t = thickness * 0.5;
    let max_ext = (mid_r + half_t).ceil() as i32 + 2;
    let bx = cx.floor() as i32 - max_ext;
    let by = cy.floor() as i32 - max_ext;
    let bsz = max_ext * 2 + 1;
    let mut raster = AaRaster::new(bx, by, bsz, bsz, bg);

    let cxf = cx - f64::from(bx);
    let cyf = cy - f64::from(by);
    let tau = std::f64::consts::TAU;

    struct PrecompArc {
        full_ring: bool,
        a0: f64,
        sw: f64,
        e0x: f64,
        e0y: f64,
        e1x: f64,
        e1y: f64,
        col: RgbColor,
    }

    let pre: Vec<PrecompArc> = layers
        .iter()
        .filter(|&&(_, sw, _)| sw.abs() > 0.05)
        .map(|&(start_deg, sweep_deg, col)| {
            let (s_deg, sw_deg) = if sweep_deg >= 0.0 {
                (start_deg, sweep_deg)
            } else {
                (start_deg + sweep_deg, -sweep_deg)
            };
            let a0 = s_deg.to_radians();
            let sw = sw_deg.to_radians();
            PrecompArc {
                full_ring: sw_deg >= 359.85,
                a0,
                sw,
                e0x: mid_r * a0.cos(),
                e0y: mid_r * a0.sin(),
                e1x: mid_r * (a0 + sw).cos(),
                e1y: mid_r * (a0 + sw).sin(),
                col,
            }
        })
        .collect();

    if pre.is_empty() {
        return;
    }

    for ly in 0..bsz {
        let dy_math = -(f64::from(ly) + 0.5 - cyf);
        for lx in 0..bsz {
            let dx = f64::from(lx) + 0.5 - cxf;
            let r = (dx * dx + dy_math * dy_math).sqrt();
            if (r - mid_r).abs() > half_t + 1.0 {
                continue;
            }
            let ang = dy_math.atan2(dx);
            for arc in &pre {
                let sdf = if arc.full_ring {
                    (r - mid_r).abs()
                } else {
                    let rel = (ang - arc.a0).rem_euclid(tau);
                    if rel <= arc.sw {
                        (r - mid_r).abs()
                    } else {
                        let d0 = ((dx - arc.e0x).powi(2) + (dy_math - arc.e0y).powi(2)).sqrt();
                        let d1 = ((dx - arc.e1x).powi(2) + (dy_math - arc.e1y).powi(2)).sqrt();
                        d0.min(d1)
                    }
                };
                let cov = (half_t + 0.5 - sdf).clamp(0.0, 1.0);
                if cov > 0.005 {
                    raster.blend_px(lx, ly, arc.col, cov);
                }
            }
        }
    }

    raster.blit();
}

/// Draws a continuous, joint-free SDF anti-aliased polyline directly onto the active FLTK surface
/// (respecting any active `push_clip` region, ideal for `Canvas.polyline` node wires & curves).
pub fn draw_aa_polyline_direct(
    pts: &[(f64, f64)],
    width: f64,
    col: RgbColor,
    bg: RgbColor,
    closed: bool,
) {
    if pts.len() < 2 {
        return;
    }
    let half_w = (width * 0.5).max(0.5);
    let pad = half_w.ceil() as i32 + 1;
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &(px, py) in pts {
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
    }
    let x0 = min_x.floor() as i32 - pad;
    let x1 = max_x.ceil() as i32 + pad;
    let y0 = min_y.floor() as i32 - pad;
    let y1 = max_y.ceil() as i32 + pad;
    let thresh = half_w + 1.0;

    for py_i in y0..=y1 {
        let py = f64::from(py_i) + 0.5;
        let mut run_start: Option<(i32, RgbColor)> = None;
        for px_i in x0..=x1 {
            let px = f64::from(px_i) + 0.5;
            let mut best_d = f64::INFINITY;
            for seg in pts.windows(2) {
                let (sx0, sy0) = seg[0];
                let (sx1, sy1) = seg[1];
                if px < sx0.min(sx1) - thresh
                    || px > sx0.max(sx1) + thresh
                    || py < sy0.min(sy1) - thresh
                    || py > sy0.max(sy1) + thresh
                {
                    continue;
                }
                let d = dist_point_to_segment(px, py, sx0, sy0, sx1, sy1);
                if d < best_d {
                    best_d = d;
                }
            }
            if closed && pts.len() >= 3 {
                let (sx0, sy0) = pts[pts.len() - 1];
                let (sx1, sy1) = pts[0];
                let d = dist_point_to_segment(px, py, sx0, sy0, sx1, sy1);
                if d < best_d {
                    best_d = d;
                }
            }
            let cov = (half_w + 0.5 - best_d).clamp(0.0, 1.0);
            if cov > 0.02 {
                let c = if cov >= 0.98 { col } else { lerp_rgb(bg, col, cov) };
                match run_start {
                    Some((rs, rc)) if rc == c => {
                        let _ = rs;
                    }
                    Some((rs, rc)) => {
                        draw::draw_rect_fill(rs, py_i, px_i - rs, 1, rc.to_fltk());
                        run_start = Some((px_i, c));
                    }
                    None => {
                        run_start = Some((px_i, c));
                    }
                }
            } else if let Some((rs, rc)) = run_start.take() {
                draw::draw_rect_fill(rs, py_i, px_i - rs, 1, rc.to_fltk());
            }
        }
        if let Some((rs, rc)) = run_start.take() {
            draw::draw_rect_fill(rs, py_i, x1 + 1 - rs, 1, rc.to_fltk());
        }
    }
}

/// Draws a 4x4 supersampled elliptical/circular filled pie sector directly onto the active FLTK surface.
#[allow(clippy::too_many_arguments)]
pub fn draw_aa_pie_sector_direct(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    start_deg: f64,
    end_deg: f64,
    fill: RgbColor,
    bg: RgbColor,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    let sweep_raw = end_deg - start_deg;
    if sweep_raw.abs() <= 0.05 {
        return;
    }
    let (s_deg, sw_deg) = if sweep_raw >= 0.0 {
        (start_deg, sweep_raw)
    } else {
        (end_deg, -sweep_raw)
    };
    let full = sw_deg >= 359.85;
    let a0 = s_deg.to_radians();
    let sw = sw_deg.to_radians();
    let tau = std::f64::consts::TAU;
    let rx = f64::from(w) * 0.5;
    let ry = f64::from(h) * 0.5;
    let offsets = [0.125_f64, 0.375, 0.625, 0.875];

    for iy in 0..h {
        let mut run_start: Option<(i32, RgbColor)> = None;
        for ix in 0..w {
            let mut hits = 0u32;
            for &sy in &offsets {
                let ny = -((f64::from(iy) + sy - ry) / ry);
                for &sx in &offsets {
                    let nx = (f64::from(ix) + sx - rx) / rx;
                    if nx * nx + ny * ny <= 1.0 {
                        if full {
                            hits += 1;
                        } else {
                            let ang = ny.atan2(nx);
                            if (ang - a0).rem_euclid(tau) <= sw {
                                hits += 1;
                            }
                        }
                    }
                }
            }
            if hits > 0 {
                let c = if hits == 16 {
                    fill
                } else {
                    lerp_rgb(bg, fill, f64::from(hits) / 16.0)
                };
                match run_start {
                    Some((_, rc)) if rc == c => {}
                    Some((rs, rc)) => {
                        draw::draw_rect_fill(x + rs, y + iy, ix - rs, 1, rc.to_fltk());
                        run_start = Some((ix, c));
                    }
                    None => run_start = Some((ix, c)),
                }
            } else if let Some((rs, rc)) = run_start.take() {
                draw::draw_rect_fill(x + rs, y + iy, ix - rs, 1, rc.to_fltk());
            }
        }
        if let Some((rs, rc)) = run_start.take() {
            draw::draw_rect_fill(x + rs, y + iy, w - rs, 1, rc.to_fltk());
        }
    }
}
