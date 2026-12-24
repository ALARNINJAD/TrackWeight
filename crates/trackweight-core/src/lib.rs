//! Hardware-independent streaming scale for TrackWeight.
//!
//! The engine continuously maps raw Force Touch pressure to a smoothed weight
//! in "grams" with an automatic zero baseline. There is no detection,
//! stabilisation or final-result state: it streams the live value.

pub mod config;
pub mod engine;
pub mod sample;

pub use config::WeighingConfig;
pub use engine::WeighingEngine;
pub use sample::TouchSample;
