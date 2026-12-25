use rune::tok::{radius, type_};
use rune::{Color, El, TextStyle, col, el, row, text};

use super::theme::Paint;

/// The instrument plate: the large surface that holds a tab's primary content.
pub fn plate(p: &Paint) -> El {
    let t = &p.t;
    col()
        .w_full()
        .max_w(448.0)
        .self_center()
        .radius(16.0)
        .fill(t.card)
        .border(p.hair, t.card_border)
        .shadow(1.0, 2.0, t.shadow)
        .shadow(8.0, 24.0, t.shadow_soft)
}

/// A titled group of rows, macOS Settings style: a small secondary header over
/// a rounded card, with hairlines between rows.
pub fn section(p: &Paint, key: &str, title: &str, rows: Vec<El>) -> El {
    let t = &p.t;
    let mut card = col()
        .w_full()
        .py(4.0)
        .radius(radius::LG)
        .fill(t.card)
        .border(p.hair, t.card_border)
        .shadow(1.0, 2.0, t.shadow)
        .shadow(4.0, 12.0, t.shadow_soft);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(
                el()
                    .h(p.hair)
                    .ml(12.0)
                    .mr(12.0)
                    .fill(t.separator)
                    .a11y_hidden(),
            );
        }
        card = card.child(r);
    }
    col()
        .key(key)
        .w_full()
        .max_w(448.0)
        .self_center()
        .gap(6.0)
        .child(
            text(title.to_string())
                .key("section-title")
                .font(type_::SECTION)
                .color(t.text_secondary)
                .ml(12.0)
                .a11y_hidden(),
        )
        .child(card)
}

/// A label on the left, a tabular monospaced value on the right.
pub fn mono_row(p: &Paint, label: &str, value: String) -> El {
    row()
        .w_full()
        .h(26.0)
        .px(12.0)
        .justify_between()
        .center_y()
        .gap(12.0)
        .child(
            text(label.to_string())
                .font(type_::BODY)
                .color(p.t.text_secondary),
        )
        .child(
            text(value)
                .font(TextStyle::new(12.0, 500.0).mono())
                .color(p.t.text),
        )
}

pub fn dot(color: Color, diameter: f32) -> El {
    el()
        .size(diameter, diameter)
        .radius(diameter / 2.0)
        .fill(color)
        .a11y_hidden()
}

pub fn error_banner(p: &Paint, message: &str) -> El {
    row()
        .w_full()
        .role("alert")
        .padding(12.0)
        .gap(8.0)
        .radius(radius::MD)
        .fill(p.warn.alpha(0.12))
        .border(p.hair, p.warn.alpha(0.32))
        .child(dot(p.warn, 8.0))
        .child(
            text(format!("Trackpad sensor unavailable: {message}"))
                .font(TextStyle::new(12.0, 500.0).lh(16.0))
                .color(p.warn)
                .wrap()
                .grow(1.0),
        )
}
