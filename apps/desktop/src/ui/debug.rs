use rune::{El, ScrollSpec, TextStyle, col, row, text};

use super::theme::Paint;
use super::widgets::{dot, error_banner, mono_row, section};
use crate::app::State;

pub fn debug_tab(s: &State, p: &Paint) -> El {
    let t = &p.t;
    let e = &s.engine;

    let (led, state) = if s.sensor_error.is_some() {
        (p.warn, "Sensor unavailable")
    } else if e.is_listening() {
        (p.success, "Capturing")
    } else {
        (t.text_secondary, "Starting…")
    };
    let mut status_rows = vec![row()
        .w_full()
        .h(34.0)
        .px(12.0)
        .justify_between()
        .center_y()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(dot(led, 8.0))
                .child(
                    text(state)
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text),
                ),
        )
        .child(
            text(format!("{} frames", s.frames_seen))
                .font(TextStyle::new(12.0, 500.0).mono())
                .color(t.text_secondary),
        )];

    if s.devices.is_empty() {
        status_rows.push(
            row()
                .w_full()
                .px(12.0)
                .py(9.0)
                .child(
                    text("No devices reported")
                        .font(TextStyle::new(13.0, 400.0))
                        .color(t.text_secondary),
                ),
        );
    } else {
        for d in &s.devices {
            let selected = s.device_id.as_deref() == Some(d.device_id.as_str());
            status_rows.push(
                row()
                    .w_full()
                    .px(12.0)
                    .py(9.0)
                    .justify_between()
                    .center_y()
                    .gap(12.0)
                    .child(
                        text(format!("{} · id {}", d.device_name, d.device_id))
                            .font(TextStyle::new(13.0, 400.0))
                            .color(if selected { t.text } else { t.text_secondary }),
                    )
                    .child(if selected {
                        text("Active")
                            .font(TextStyle::new(12.0, 600.0))
                            .color(p.success)
                    } else {
                        text(format!("family {}", d.family_id))
                            .font(TextStyle::new(12.0, 500.0).mono())
                            .color(t.text_secondary)
                    }),
            );
        }
    }

    let engine_rows = vec![
        mono_row(p, "Weight", format!("{:.3}", e.live_weight())),
        mono_row(p, "Raw mean", format!("{:.3}", e.mean_raw())),
        mono_row(p, "Auto-zero", format!("{:.3}", e.zero_offset())),
        mono_row(p, "Target", format!("{:.3}", e.target_weight())),
        mono_row(p, "History", format!("{} / 10", e.history_len())),
    ];

    let touch_rows = match s.last_frame.first() {
        Some(touch) => vec![
            mono_row(p, "ID", format!("{}", touch.id)),
            mono_row(p, "State", format!("{}", touch.state)),
            mono_row(p, "Pressure", format!("{:.3}", touch.pressure)),
            mono_row(p, "Total", format!("{:.3}", touch.total)),
            mono_row(
                p,
                "Position",
                format!("({:.3}, {:.3})", touch.pos_x, touch.pos_y),
            ),
            mono_row(
                p,
                "Axes",
                format!("major {:.3} · minor {:.3}", touch.major_axis, touch.minor_axis),
            ),
            mono_row(p, "Angle", format!("{:.3}", touch.angle)),
            mono_row(p, "Density", format!("{:.3}", touch.density)),
        ],
        None => vec![
            col()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(2.0)
                .child(
                    text("No touch data yet")
                        .font(TextStyle::new(13.0, 500.0))
                        .color(t.text),
                )
                .child(
                    text("Place an object on the trackpad to see its touch fields.")
                        .font(TextStyle::new(12.0, 400.0).lh(16.0))
                        .color(t.text_secondary)
                        .wrap(),
                ),
        ],
    };

    let mut list = col()
        .key("debug-tab")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(16.0);
    if let Some(err) = &s.sensor_error {
        list = list.child(error_banner(p, err));
    }
    list.child(section(p, "diagnostics-status", "Status", status_rows))
        .child(section(p, "diagnostics-engine", "Engine", engine_rows))
        .child(section(p, "diagnostics-touch", "Latest touch", touch_rows))
}
