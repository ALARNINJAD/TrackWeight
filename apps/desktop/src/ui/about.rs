use rune::{El, TextStyle, col, el, row, text};

use super::theme::Pal;
use super::widgets::card;
use crate::app::State;

pub fn about_tab(_s: &State, pal: &Pal) -> El {
    let mut limits = col().w_full().gap(6.0);
    for item in [
        "Requires physical contact; very light or non-conductive objects may not register",
        "Readings can drift when placing objects",
        "Metal and magnetic objects may not work reliably",
        "Not a certified or calibrated weighing instrument",
    ] {
        limits = limits.child(
            row()
                .items_center()
                .gap(8.0)
                .child(el().size(5.0, 5.0).radius(2.5).fill(pal.warn))
                .child(
                    text(item)
                        .font(TextStyle::new(12.0, 500.0))
                        .color(pal.muted)
                        .wrap()
                        .grow(1.0),
                ),
        );
    }
    card(pal)
        .gap(12.0)
        .child(
            text("About TrackWeight")
                .font(TextStyle::new(18.0, 700.0))
                .color(pal.text),
        )
        .child(
            text("TrackWeight turns your MacBook's Force Touch trackpad into a live streaming scale. It reads pressure values from Apple's MultitouchSupport framework and estimates weight in grams with automatic zeroing.")
                .font(TextStyle::new(13.0, 400.0))
                .color(pal.muted)
                .wrap(),
        )
        .child(el().h(2.0))
        .child(
            text("IMPORTANT LIMITATIONS")
                .font(TextStyle::new(11.0, 700.0))
                .color(pal.warn),
        )
        .child(limits)
        .child(el().h(2.0))
        .child(
            text("Built with Rust + Rune · v0.1")
                .font(TextStyle::new(11.5, 500.0).mono())
                .color(pal.faint)
                .wrap(),
        )
}
