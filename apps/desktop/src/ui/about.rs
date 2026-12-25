use rune::tok::radius;
use rune::{El, TextStyle, col, el, row, text};

use super::theme::Paint;
use super::widgets::{dot, section};
use crate::app::State;

pub fn about_tab(_s: &State, p: &Paint) -> El {
    let t = &p.t;

    let mut limits = Vec::new();
    for item in [
        "Requires physical contact; very light or non-conductive objects may not register",
        "Readings can drift when placing objects",
        "Metal and magnetic objects may not work reliably",
        "Not a certified or calibrated weighing instrument",
    ] {
        limits.push(
            row()
                .w_full()
                .px(12.0)
                .py(9.0)
                .gap(10.0)
                .items_start()
                .child(el().h(18.0).center_y().child(dot(p.warn, 6.0)))
                .child(
                    text(item)
                        .font(TextStyle::new(13.0, 400.0).lh(18.0))
                        .color(t.text)
                        .wrap()
                        .grow(1.0),
                ),
        );
    }

    let intro = col()
        .key("about-intro")
        .w_full()
        .max_w(448.0)
        .self_center()
        .gap(2.0)
        .child(
            text("TrackWeight")
                .font(TextStyle::new(26.0, 700.0).lh(32.0).tracking(-0.4))
                .color(t.text),
        )
        .child(
            text(format!(
                "Force Touch scale · Version {}",
                env!("CARGO_PKG_VERSION")
            ))
            .font(TextStyle::new(13.0, 400.0).lh(18.0))
            .color(t.text_secondary),
        );

    let description = col()
        .w_full()
        .max_w(448.0)
        .self_center()
        .padding(16.0)
        .radius(radius::LG)
        .fill(t.card)
        .border(p.hair, t.card_border)
        .shadow(1.0, 2.0, t.shadow)
        .shadow(4.0, 12.0, t.shadow_soft)
        .child(
            text("TrackWeight turns your MacBook's Force Touch trackpad into a live streaming scale. It reads pressure values from Apple's MultitouchSupport framework and estimates weight in grams with automatic zeroing.")
                .font(TextStyle::new(13.0, 400.0).lh(20.0))
                .color(t.text_secondary)
                .wrap(),
        );

    let footer = text("Built with Rust and Rune")
        .font(TextStyle::new(11.0, 400.0).lh(14.0))
        .color(t.text_secondary)
        .ml(4.0);

    col()
        .key("about-tab")
        .w_full()
        .gap(16.0)
        .child(intro)
        .child(description)
        .child(section(p, "about-limitations", "Limitations", limits))
        .child(footer)
}
