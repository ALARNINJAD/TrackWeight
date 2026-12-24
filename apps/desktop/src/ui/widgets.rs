use rune::{Color, El, TextStyle, col, el, row, text};

use super::theme::Pal;

pub fn card(pal: &Pal) -> El {
    col()
        .w_full()
        .max_w(420.0)
        .self_center()
        .grow(1.0)
        .min_h(0.0)
        .padding(28.0)
        .gap(14.0)
        .radius(24.0)
        .fill(pal.card)
        .border(1.0, pal.card_border)
        .shadow(18.0, 44.0, Color::srgba_u8(0, 0, 0, 70))
}

pub fn trackpad_glyph(pal: &Pal, w: f32, h: f32) -> El {
    el().size(w, h)
        .radius(h * 0.22)
        .border(2.0, pal.accent)
        .center()
        .child(
            el().size(w * 0.2, w * 0.2)
                .radius(w * 0.1)
                .fill(pal.accent_alt),
        )
}

pub fn status_dot(pal: &Pal, active: bool, warn: bool) -> El {
    let c = if warn {
        pal.warn
    } else if active {
        pal.success
    } else {
        pal.faint
    };
    el().size(9.0, 9.0).radius(4.5).fill(c)
}

pub fn error_banner(pal: &Pal, message: &str) -> El {
    row()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(12.0)
        .fill(pal.warn.alpha(0.14))
        .border(1.0, pal.warn.alpha(0.35))
        .child(
            text(format!("Trackpad sensor unavailable: {message}"))
                .font(TextStyle::new(11.5, 500.0))
                .color(pal.warn)
                .wrap(),
        )
}

pub fn mono_line(pal: &Pal, s: &str) -> El {
    text(s.to_string())
        .font(TextStyle::new(11.5, 500.0).mono())
        .color(pal.muted)
}
