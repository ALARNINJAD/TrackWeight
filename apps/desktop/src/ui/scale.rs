use rune::{El, LineCap, Shape, TextStyle, col, el, row, text};

use super::theme::Paint;
use super::widgets::{dot, error_banner, plate};
use crate::app::{RIPPLE_LIFE, State, TRACE_LEN};

const TRACE_W: f32 = 400.0;
const TRACE_H: f32 = 44.0;

/// Readout typography: 80 pt semibold tabular figures.
const DIGIT_SIZE: f32 = 80.0;
/// How long the peak caption glows after the displayed peak goes up, in seconds.
const PEAK_FLASH: f32 = 0.55;

pub fn scale_tab(s: &State, p: &Paint, reduced: bool) -> El {
    let t = &p.t;
    let weight = s.engine.live_weight();
    let mut card = plate(p).grow(1.0).min_h(0.0).padding(24.0).gap(12.0);
    if !reduced {
        let (dx, dy, rot) = s.impact.plate();
        if dx.abs() > 0.01 || dy.abs() > 0.01 || rot.abs() > 0.00005 {
            let (sin, cos) = rot.sin_cos();
            card = card.transform_matrix([cos, sin, -sin, cos, dx, dy]);
        }
    }
    if let Some(err) = &s.sensor_error {
        card = card.child(error_banner(p, err));
    }

    let (mut led, state) = if s.sensor_error.is_some() {
        (p.warn, "Sensor unavailable")
    } else if s.engine.is_listening() {
        (p.success, "Capturing")
    } else {
        (t.text_secondary, "Starting…")
    };
    let mut led_size = 8.0;
    if !reduced && s.sensor_error.is_none() && s.engine.is_listening() {
        // A slow breath while capturing; a strike flashes the LED to full and swells it.
        let now = s.now as f32;
        let breathe = 0.62 + 0.38 * (0.5 + 0.5 * (now * 2.6).sin());
        let tremor = s.impact.tremor();
        led = led.alpha(breathe.max(tremor));
        led_size += 2.5 * tremor;
    }
    let status = row()
        .key("scale-status")
        .role("status")
        .label(format!("Status: {state}"))
        .w_full()
        .gap(8.0)
        .center_y()
        .child(dot(led, led_size))
        .child(
            text(state)
                .font(TextStyle::new(12.0, 500.0).lh(15.0))
                .color(t.text_secondary)
                .a11y_hidden(),
        );

    let hint = if weight.abs() < 0.05 {
        el().h(18.0).center().child(
            text("Place an object on the trackpad.")
                .font(TextStyle::new(12.0, 400.0).lh(16.0))
                .color(t.text_secondary),
        )
    } else {
        el().h(18.0)
    };

    card.child(status)
        .child(
            el()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .center()
                .child(
                    col()
                        .items_center()
                        .gap(2.0)
                        .child(readout(s, p, reduced, weight))
                        .child(hint),
                ),
        )
        .child(trace_strip(s, p, reduced))
}

fn digit_font() -> TextStyle {
    TextStyle::new(DIGIT_SIZE, 600.0).features("'tnum' 1")
}

/// The live weight readout followed by the unit. The whole value is one accessible
/// label; the glyphs are decorative.
fn readout(s: &State, p: &Paint, reduced: bool, weight: f32) -> El {
    let label = format!("{weight:.1}");
    let stretch = if reduced { 0.0 } else { s.impact.stretch() };
    let mut unit = el().pl(8.0).a11y_hidden().child(
        text("g")
            .key("stream-unit")
            .font(TextStyle::new(24.0, 500.0))
            .color(p.t.text_secondary),
    );
    if stretch.abs() > 0.0005 {
        // The unit hops a little in the direction of travel: up while gaining, down
        // while losing.
        let hop = -3.0 * (stretch / 0.04).clamp(-1.0, 1.0);
        unit = unit.transform_matrix([1.0, 0.0, 0.0, 1.0, 0.0, hop]);
    }

    let mut number = row()
        .key("scale-stream")
        .role("text")
        .label(format!("{label} grams"))
        .items_baseline()
        .justify_center()
        .child(
            text(label)
                .key("stream-weight")
                .font(digit_font())
                .color(p.t.text)
                .a11y_hidden(),
        )
        .child(unit);
    // Lean the digits in the direction of travel: taller while gaining weight,
    // wider while losing it, by an amount set by the current speed.
    if stretch.abs() > 0.0005 {
        number = number.transform_matrix([
            1.0 - 0.45 * stretch,
            0.0,
            0.0,
            1.0 + stretch,
            0.0,
            0.0,
        ]);
    }
    number
}

fn trace_strip(s: &State, p: &Paint, reduced: bool) -> El {
    let t = &p.t;
    let speed = if reduced { 0.0 } else { s.impact.speed().abs() };
    let speed_norm = (speed / 120.0).clamp(0.0, 1.0);
    let head_r = 3.0 + 2.2 * speed_norm;
    let samples: Vec<f32> = s.trace.iter().copied().collect();
    let peak = samples.iter().copied().fold(0.0_f32, f32::max);
    let top = nice_ceiling(peak * 1.1);
    // Leave a few points under the line so the head dot never touches the window edge.
    let base_y = TRACE_H - 6.5;
    let top_y = 4.0;

    let mut points = Vec::with_capacity(samples.len());
    let offset = TRACE_LEN.saturating_sub(samples.len());
    for (i, &v) in samples.iter().enumerate() {
        let x = (offset + i) as f32 / (TRACE_LEN - 1) as f32 * TRACE_W;
        let y = base_y - (v.max(0.0) / top).min(1.0) * (base_y - top_y);
        points.push([x, y]);
    }

    let mut shape = Shape::new().line(
        [0.0, TRACE_H - 0.5],
        [TRACE_W, TRACE_H - 0.5],
        1.0,
        LineCap::Butt,
        t.separator,
    );
    if let Some(&last) = points.last() {
        let cx = last[0].clamp(head_r, TRACE_W - head_r);
        let cy = last[1];
        // Shockwave domes raised by strikes and drops expand from the trace head.
        if !reduced {
            for ripple in s.impact.ripples() {
                let age = s.impact.time() - ripple.born;
                if !(0.0..RIPPLE_LIFE).contains(&age) {
                    continue;
                }
                let progress = age / RIPPLE_LIFE;
                let ease = 1.0 - (1.0 - progress).powi(2);
                let room = (cy - 1.0).max(4.0);
                let radius =
                    (head_r + 3.0 + (10.0 + 18.0 * ripple.strength) * ease).min(room);
                let alpha = (1.0 - progress).powi(2) * (0.28 + 0.34 * ripple.strength);
                shape = shape.stroke(
                    upper_dome(cx, cy, radius),
                    1.8,
                    p.accent.alpha(alpha),
                );
            }
        }
        // A soft halo around the head grows with speed.
        if speed_norm > 0.02 {
            shape = shape.fill(
                circle(cx, cy, head_r + 3.5 + 5.0 * speed_norm),
                p.accent.alpha(0.14 * speed_norm),
            );
        }
        shape = shape
            .stroke(points, 2.0, p.accent)
            .fill(circle(cx, cy, head_r), p.accent);
    }

    let peak_text = if peak >= 0.05 {
        format!("peak {peak:.1} g")
    } else {
        String::new()
    };
    // Glow the peak caption when the displayed peak goes up.
    let flash = if reduced || peak < 0.05 {
        0.0
    } else {
        let age = (s.now - s.peak_at).max(0.0) as f32;
        (1.0 - age / PEAK_FLASH).clamp(0.0, 1.0)
    };
    let peak_color = t.text_secondary.mix(p.accent_text, flash);
    let caption = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            text("Last 5 seconds")
                .font(TextStyle::new(11.0, 500.0).lh(14.0))
                .color(t.text_secondary),
        )
        .child(
            text(peak_text)
                .key("peak-caption")
                .font(TextStyle::new(11.0, 500.0).lh(14.0))
                .color(peak_color),
        );

    col()
        .key("trace-block")
        .w_full()
        .gap(8.0)
        .child(caption)
        .child(
            el()
                .key("trace")
                .size(TRACE_W, TRACE_H)
                .self_center()
                .role("img")
                .label(format!(
                    "Weight over the last 5 seconds, peak {peak:.1} grams"
                ))
                .clip_rounded(0.0)
                .child(el().size(TRACE_W, TRACE_H).shape(shape)),
        )
}

fn circle(cx: f32, cy: f32, r: f32) -> Vec<[f32; 2]> {
    (0..20)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 20.0;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

/// A half circle over the baseline: the shockwave dome above the trace head.
fn upper_dome(cx: f32, cy: f32, r: f32) -> Vec<[f32; 2]> {
    (0..=16)
        .map(|i| {
            let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 16.0;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

/// Rounds a full-scale value up to 1, 2, 5 or 10 times a power of ten (at least 1 g).
fn nice_ceiling(v: f32) -> f32 {
    let v = v.max(1.0);
    let mag = 10_f32.powf(v.log10().floor());
    let m = v / mag;
    let step = if m <= 1.0 {
        1.0
    } else if m <= 2.0 {
        2.0
    } else if m <= 5.0 {
        5.0
    } else {
        10.0
    };
    step * mag
}
