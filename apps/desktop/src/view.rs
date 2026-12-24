use rune::{Color, Cx, El, Spring, TextStyle, Tx, col, el, row, text};

use crate::app::{State, Tab, ThemeMode};
use crate::ui::about::about_tab;
use crate::ui::debug::debug_tab;
use crate::ui::scale::scale_tab;
use crate::ui::theme::{Pal, palette, theme_icon};
use crate::ui::widgets::trackpad_glyph;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.theme {
        ThemeMode::System => cx.system_dark(),
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
    };
    let pal = palette(dark);
    let header = header(s, &pal);
    let body = match s.tab {
        Tab::Scale => scale_tab(s, &pal),
        Tab::Debug => debug_tab(s, &pal),
        Tab::About => about_tab(s, &pal),
    };
    col()
        .key("root")
        .w_full()
        .h_full()
        .padding(22.0)
        .pt(46.0)
        .gap(16.0)
        .gradient(pal.bg_top, pal.bg_bottom)
        .child(header)
        .child(body)
}

fn header(s: &State, pal: &Pal) -> El {
    let logo_pal = palette(true);
    let logo = el()
        .size(38.0, 38.0)
        .radius(11.0)
        .gradient(pal.accent_alt, pal.accent)
        .center()
        .child(trackpad_glyph(
            &Pal {
                accent: Color::srgba_u8(255, 255, 255, 230),
                accent_alt: Color::srgba_u8(255, 255, 255, 255),
                ..logo_pal
            },
            22.0,
            14.0,
        ));
    let title = col()
        .gap(1.0)
        .child(
            text("TrackWeight")
                .font(TextStyle::new(15.0, 700.0))
                .color(pal.text),
        )
        .child(
            text("Force Touch scale")
                .font(TextStyle::new(11.0, 500.0))
                .color(pal.muted),
        );
    let mut tabs = row().gap(4.0).items_center();
    for (label, tab) in [
        ("Scale", Tab::Scale),
        ("Debug", Tab::Debug),
        ("About", Tab::About),
    ] {
        let selected = s.tab == tab;
        let pill = el()
            .key(format!("tab-{label}"))
            .role("tab")
            .label(label)
            .focusable(true)
            .h(30.0)
            .px(12.0)
            .radius(15.0)
            .center()
            .fill(if selected {
                pal.accent_soft
            } else {
                Color::srgba_u8(0, 0, 0, 0)
            })
            .hover(pal.card)
            .motion(rune::tok::motion::SNAPPY)
            .on_press(move |s: &mut State| s.tab = tab)
            .child(
                text(label)
                    .font(TextStyle::new(12.0, 600.0))
                    .color(if selected { pal.accent } else { pal.muted }),
            );
        tabs = tabs.child(pill);
    }
    let theme_button = el()
        .key("theme-cycle")
        .role("button")
        .label(format!("Appearance: {}", s.theme.label()))
        .help(format!("Appearance: {} (click to change)", s.theme.label()))
        .focusable(true)
        .size(28.0, 28.0)
        .radius(14.0)
        .center()
        .fill(pal.elevated)
        .hover(pal.card_border)
        .press_scale(0.94)
        .press_motion(Spring::new(0.12, 0.0), Spring::new(0.2, 0.1))
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.theme = s.theme.next();
            tx.set_color_scheme(s.theme.scheme());
        })
        .child(theme_icon(pal, s.theme));

    row()
        .w_full()
        .window_drag()
        .justify_between()
        .items_center()
        .child(row().gap(10.0).items_center().child(logo).child(title))
        .child(
            row()
                .gap(6.0)
                .items_center()
                .child(theme_button)
                .child(tabs),
        )
}
