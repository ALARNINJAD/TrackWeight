//! TrackWeight — a live streaming Force Touch scale built with Rune.

#![forbid(unsafe_code)]

mod app;
mod ui;
mod view;

use app::{State, Tab, ThemeMode};
use rune::AppSpec;

fn main() {
    rune::prewarm_gpu();
    rune::run(AppSpec::<State> {
        scenes: &[
            ("default", |_| {}),
            ("demo", |s| {
                s.demo = true;
                s.tab = Tab::Scale;
            }),
            ("light", |s| s.theme = ThemeMode::Light),
            ("dark", |s| s.theme = ThemeMode::Dark),
            ("demo-light", |s| {
                s.demo = true;
                s.theme = ThemeMode::Light;
            }),
            ("demo-dark", |s| {
                s.demo = true;
                s.theme = ThemeMode::Dark;
            }),
            ("heavy", |s| {
                s.demo = true;
                s.demo_peak = 1500.0;
            }),
            ("debug", |s| s.tab = Tab::Debug),
            ("about", |s| s.tab = Tab::About),
        ],
        setup: Some(app::setup),
        poll: Some(app::poll),
        min_size: Some((480.0, 600.0)),
        ..AppSpec::new("TrackWeight", (480.0, 720.0), State::new, view::view)
    });
}
