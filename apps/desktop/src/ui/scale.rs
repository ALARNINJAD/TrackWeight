use rune::{Align, El, TextStyle, el, row, text};

use super::theme::Pal;
use super::widgets::{card, error_banner};
use crate::app::State;

pub fn scale_tab(s: &State, pal: &Pal) -> El {
    let weight = s.engine.live_weight();
    let number = row()
        .items_center()
        .justify_center()
        .gap(10.0)
        .child(
            el().w(280.0).justify_end().child(
                text(format!("{weight:.1}"))
                    .key("stream-weight")
                    .font(TextStyle::new(88.0, 700.0))
                    .color(pal.text)
                    .align(Align::End),
            ),
        )
        .child(
            el().w(92.0).child(
                text("grams")
                    .key("stream-unit")
                    .font(TextStyle::new(17.0, 600.0))
                    .color(pal.muted),
            ),
        );
    let mut c = card(pal).items_center().justify_center();
    if let Some(err) = &s.sensor_error {
        c = c.child(error_banner(pal, err));
    }
    c.child(el().key("scale-stream").w_full().center().child(number))
}
