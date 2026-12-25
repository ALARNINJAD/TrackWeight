use rune::tok::{motion, radius, type_};
use rune::{Color, Cx, El, TextStyle, col, el, row, text};

use crate::app::{State, Tab, ThemeMode};
use crate::ui::about::about_tab;
use crate::ui::debug::debug_tab;
use crate::ui::scale::scale_tab;
use crate::ui::theme::{Paint, paint};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.theme {
        ThemeMode::System => cx.system_dark(),
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
    };
    let p = paint(dark, cx.env().scale);
    let insets = cx.chrome_insets();
    let reduced = cx.is_reduced_motion() || cx.system_reduced_motion();
    let body = match s.tab {
        Tab::Scale => scale_tab(s, &p, reduced),
        Tab::Debug => debug_tab(s, &p),
        Tab::About => about_tab(s, &p),
    };
    col()
        .key("root")
        .w_full()
        .h_full()
        .fill(p.t.bg)
        .child(titlebar(&p, insets.leading, insets.trailing))
        .child(
            col()
                .key("content")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(16.0)
                .pt(4.0)
                .pb(20.0)
                .gap(16.0)
                .child(tabs(s.tab, &p))
                .child(body),
        )
}

fn titlebar(p: &Paint, leading: f32, trailing: f32) -> El {
    row()
        .key("titlebar")
        .w_full()
        .h(44.0)
        .pl(leading.max(16.0))
        .pr(trailing.max(16.0))
        .center_y()
        .justify_center()
        .window_drag()
        .child(
            text("TrackWeight")
                .key("title")
                .font(TextStyle::new(13.0, 600.0).lh(16.0))
                .color(p.t.text),
        )
}

fn tabs(current: Tab, p: &Paint) -> El {
    const ITEMS: [(Tab, &str); 3] = [
        (Tab::Scale, "Scale"),
        (Tab::Debug, "Debug"),
        (Tab::About, "About"),
    ];
    let (w, h, pad) = (246.0, 28.0, 2.0);
    let seg = (w - 2.0 * pad) / 3.0;
    let idx = ITEMS.iter().position(|(t, _)| *t == current).unwrap_or(0);
    let mut segments = row().key("tab-segments");
    for (i, (tab, name)) in ITEMS.into_iter().enumerate() {
        let selected = i == idx;
        segments = segments.child(
            el().key(format!("tab-{name}"))
                .role("segment")
                .label(name)
                .checked(selected)
                .focusable(true)
                .size(seg, h - 2.0 * pad)
                .center()
                .radius(radius::SM)
                .hover(if selected {
                    Color::TRANSPARENT
                } else {
                    p.t.hover
                })
                .on_press(move |s: &mut State| s.tab = tab)
                .child(
                    text(name)
                        .key("label")
                        .font(type_::LABEL)
                        .color(if selected {
                            p.t.text
                        } else {
                            p.t.text_secondary
                        })
                        .a11y_hidden(),
                ),
        );
    }
    el().key("tabs")
        .role("segmented")
        .label("Section")
        .self_center()
        .size(w, h)
        .padding(pad)
        .radius(radius::MD)
        .fill(p.t.control_track)
        .motion(motion::SNAPPY)
        .child(
            el().key("tab-indicator")
                .size(seg, h - 2.0 * pad)
                .absolute(pad + idx as f32 * seg, pad)
                .radius(radius::SM)
                .fill(p.t.indicator)
                .shadow(1.0, 3.0, p.t.shadow)
                .shadow(0.0, 0.5, p.t.edge)
                .lead(motion::LEAD, motion::DEFAULT)
                .a11y_hidden(),
        )
        .child(segments)
}
