use rune::{El, TextStyle, col, el, row, text};

use super::theme::Pal;
use super::widgets::{card, error_banner, mono_line, status_dot};
use crate::app::State;

pub fn debug_tab(s: &State, pal: &Pal) -> El {
    let mut device_rows = col().w_full().gap(4.0);
    if s.devices.is_empty() {
        device_rows = device_rows.child(
            text("No devices reported")
                .font(TextStyle::new(12.0, 500.0))
                .color(pal.faint),
        );
    } else {
        for d in &s.devices {
            let selected = s.device_id.as_deref() == Some(d.device_id.as_str());
            device_rows = device_rows.child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        text(format!("{} · id {}", d.device_name, d.device_id))
                            .font(TextStyle::new(12.0, 500.0))
                            .color(if selected { pal.text } else { pal.muted }),
                    )
                    .child(if selected {
                        text("active")
                            .font(TextStyle::new(11.0, 600.0))
                            .color(pal.success)
                    } else {
                        text(format!("family {}", d.family_id))
                            .font(TextStyle::new(11.0, 500.0).mono())
                            .color(pal.faint)
                    }),
            );
        }
    }
    let mut raw = col().w_full().gap(3.0);
    if let Some(t) = s.last_frame.first() {
        raw = raw
            .child(mono_line(pal, &format!("id        {}", t.id)))
            .child(mono_line(pal, &format!("state     {}", t.state)))
            .child(mono_line(pal, &format!("pressure  {:.3}", t.pressure)))
            .child(mono_line(pal, &format!("total     {:.3}", t.total)))
            .child(mono_line(
                pal,
                &format!("pos       ({:.3}, {:.3})", t.pos_x, t.pos_y),
            ))
            .child(mono_line(
                pal,
                &format!(
                    "axis      major {:.3} minor {:.3}",
                    t.major_axis, t.minor_axis
                ),
            ))
            .child(mono_line(pal, &format!("angle     {:.3}", t.angle)))
            .child(mono_line(pal, &format!("density   {:.3}", t.density)));
    } else {
        raw = raw.child(
            text("No touch data yet — place an object on the trackpad.")
                .font(TextStyle::new(12.0, 500.0))
                .color(pal.faint)
                .wrap(),
        );
    }
    let e = &s.engine;
    let mut c = card(pal).gap(10.0);
    if let Some(err) = &s.sensor_error {
        c = c.child(error_banner(pal, err));
    }
    c.child(
        text("Raw touch data & diagnostics")
            .font(TextStyle::new(17.0, 700.0))
            .color(pal.text),
    )
    .child(
        row()
            .gap(8.0)
            .items_center()
            .child(status_dot(pal, e.is_listening(), s.sensor_error.is_some()))
            .child(
                text(if s.sensor_error.is_some() {
                    "sensor error"
                } else {
                    "capturing"
                })
                .font(TextStyle::new(12.0, 600.0))
                .color(pal.muted),
            )
            .child(
                text(format!("frames {}", s.frames_seen))
                    .font(TextStyle::new(11.0, 500.0).mono())
                    .color(pal.faint),
            ),
    )
    .child(device_rows)
    .child(el().h(1.0).w_full().fill(pal.card_border))
    .child(
        col()
            .w_full()
            .gap(3.0)
            .child(mono_line(
                pal,
                &format!("weight      {:.3}", e.live_weight()),
            ))
            .child(mono_line(pal, &format!("raw mean    {:.3}", e.mean_raw())))
            .child(mono_line(
                pal,
                &format!("auto-zero   {:.3}", e.zero_offset()),
            ))
            .child(mono_line(
                pal,
                &format!("target      {:.3}", e.target_weight()),
            ))
            .child(mono_line(
                pal,
                &format!("history     {} / 10", e.history_len()),
            )),
    )
    .child(el().h(1.0).w_full().fill(pal.card_border))
    .child(raw)
}
