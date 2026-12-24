use crate::config::WeighingConfig;
use crate::sample::TouchSample;

/// Deterministic streaming scale engine.
///
/// Feed raw touch frames with monotonic timestamps; read [`Self::live_weight`]
/// whenever it changes. The value is a smoothed rolling mean of the first
/// touch's pressure minus an automatic zero baseline. There is no result state
/// or stabilisation step.
#[derive(Debug, Clone)]
pub struct WeighingEngine {
    config: WeighingConfig,
    listening: bool,
    history: Vec<f32>,
    mean_raw: f32,
    smoothed: f32,
    zero: f32,
    last_sample_at: f64,
    now: f64,
}

impl Default for WeighingEngine {
    fn default() -> Self {
        Self::new(WeighingConfig::default())
    }
}

impl WeighingEngine {
    pub fn new(config: WeighingConfig) -> Self {
        Self {
            config,
            listening: false,
            history: Vec::with_capacity(config.history_size),
            mean_raw: 0.0,
            smoothed: 0.0,
            zero: 0.0,
            last_sample_at: 0.0,
            now: 0.0,
        }
    }

    pub fn config(&self) -> &WeighingConfig {
        &self.config
    }

    pub fn is_listening(&self) -> bool {
        self.listening
    }

    /// Rolling mean of raw pressure samples (last `history_size` frames).
    pub fn mean_raw(&self) -> f32 {
        self.mean_raw
    }

    /// Current auto-zero baseline subtracted from raw pressure.
    pub fn zero_offset(&self) -> f32 {
        self.zero
    }

    /// Target weight before display smoothing (never negative).
    pub fn target_weight(&self) -> f32 {
        (self.mean_raw - self.zero).max(0.0)
    }

    /// The streamed weight shown to the user (smoothed, never negative).
    pub fn live_weight(&self) -> f32 {
        self.smoothed
    }

    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn pressure_history(&self) -> &[f32] {
        &self.history
    }

    /// Begin listening (idempotent).
    pub fn start(&mut self, now: f64) {
        self.now = now;
        self.listening = true;
        self.last_sample_at = now;
    }

    /// Stop listening and clear live state (keeps the zero baseline).
    pub fn reset(&mut self, now: f64) {
        self.now = now;
        self.listening = false;
        self.history.clear();
        self.mean_raw = 0.0;
        self.smoothed = 0.0;
    }

    /// Re-arm immediately.
    pub fn restart(&mut self, now: f64) {
        self.reset(now);
        self.start(now);
    }

    /// Feed one sensor frame. An empty array means no active touches (zero
    /// pressure). Only the first touch's `pressure` is used.
    pub fn on_touch_frame(&mut self, now: f64, samples: &[TouchSample]) -> bool {
        self.now = now;
        if !self.listening {
            return false;
        }
        let raw = samples.first().map(|s| s.pressure).unwrap_or(0.0);
        self.ingest(now, raw)
    }

    fn ingest(&mut self, now: f64, raw: f32) -> bool {
        if !raw.is_finite() {
            return false;
        }
        let raw = raw.max(0.0);
        let before = self.smoothed;
        self.last_sample_at = now;

        // Lift-off / idle band: the raw reading is back at or near the
        // baseline. Treat it as the new zero and snap the streamed weight to
        // zero at once instead of letting the rolling window decay slowly.
        if raw <= self.zero + self.config.lift_band {
            self.zero = raw;
            self.history.clear();
            self.history.push(raw);
            self.mean_raw = raw;
            self.smoothed = 0.0;
            return before != 0.0;
        }

        self.history.push(raw);
        if self.history.len() > self.config.history_size {
            let overflow = self.history.len() - self.config.history_size;
            self.history.drain(..overflow);
        }
        let mut sum: f32 = 0.0;
        for &p in &self.history {
            sum += p;
        }
        self.mean_raw = sum / self.history.len() as f32;

        let target = self.target_weight();
        self.smoothed += (target - self.smoothed) * self.config.smoothing;
        if self.smoothed < 0.0 {
            self.smoothed = 0.0;
        }
        self.smoothed != before
    }

    /// Advance timers and handle missing sensor frames (treat silence as zero).
    pub fn tick(&mut self, now: f64) -> bool {
        self.now = now;
        if !self.listening {
            return false;
        }
        if now - self.last_sample_at > self.config.idle_sample_timeout {
            return self.ingest(now, 0.0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(engine: &mut WeighingEngine, t: f64, pressure: f32) -> bool {
        engine.on_touch_frame(t, &[TouchSample::from_pressure(pressure)])
    }

    fn frame(engine: &mut WeighingEngine, t: f64, pressure: f32) {
        feed(engine, t, pressure);
        engine.tick(t);
    }

    #[test]
    fn rolling_mean_uses_last_ten_samples() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..15 {
            feed(&mut e, i as f64 * 0.016, 3.0 + (i % 3) as f32 * 0.2);
        }
        assert_eq!(e.history_len(), 10);
        let expected = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
            .iter()
            .map(|i| 3.0 + (i % 3) as f32 * 0.2)
            .sum::<f32>()
            / 10.0;
        assert!((e.mean_raw() - expected).abs() < 1e-4);
    }

    #[test]
    fn streamed_weight_rises_smoothly_with_pressure() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        let mut prev = 0.0f32;
        for i in 0..120 {
            frame(&mut e, i as f64 / 60.0, 7.0);
            let w = e.live_weight();
            assert!(w >= prev - 1e-5, "monotonic rise: {prev} -> {w}");
            assert!(w - prev < 2.0, "no jumps: {prev} -> {w}");
            prev = w;
        }
        assert!(
            (e.live_weight() - 7.0).abs() < 0.05,
            "weight = {}",
            e.live_weight()
        );
    }

    #[test]
    fn streams_every_frame_without_result_state() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..120 {
            frame(&mut e, i as f64 / 60.0, 5.0);
        }
        assert!((e.live_weight() - 5.0).abs() < 0.05);
        for i in 0..60 {
            frame(&mut e, 2.0 + i as f64 / 60.0, 8.0);
        }
        assert!(
            (e.live_weight() - 8.0).abs() < 0.1,
            "weight = {}",
            e.live_weight()
        );
    }

    #[test]
    fn zero_baseline_is_subtracted_from_stream() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..300 {
            frame(&mut e, i as f64 / 60.0, 1.5);
        }
        assert!(
            e.live_weight() < 0.05,
            "resting weight = {}",
            e.live_weight()
        );
        let zero = e.zero_offset();
        assert!(zero > 1.0 && zero < 1.6, "zero = {zero}");
        for i in 0..120 {
            frame(&mut e, 5.0 + i as f64 / 60.0, 8.5);
        }
        assert!(
            (e.live_weight() - 7.0).abs() < 0.15,
            "weight = {}",
            e.live_weight()
        );
    }

    #[test]
    fn sudden_removal_returns_to_zero_immediately() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..120 {
            frame(&mut e, i as f64 / 60.0, 7.0);
        }
        assert!(e.live_weight() > 6.5);
        feed(&mut e, 2.0, 0.0);
        assert_eq!(e.live_weight(), 0.0);
        assert_eq!(e.zero_offset(), 0.0);
    }

    #[test]
    fn silent_sensor_frames_return_to_zero() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..120 {
            frame(&mut e, i as f64 / 60.0, 5.0);
        }
        assert!(e.live_weight() > 4.5);
        e.tick(3.0);
        assert_eq!(e.live_weight(), 0.0);
    }

    #[test]
    fn nan_pressure_is_ignored() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..60 {
            frame(&mut e, i as f64 / 60.0, 6.0);
        }
        let before = e.live_weight();
        for i in 0..5 {
            e.on_touch_frame(
                1.0 + 0.01 * i as f64,
                &[TouchSample::from_pressure(f32::NAN)],
            );
        }
        assert!(e.live_weight().is_finite());
        assert_eq!(e.live_weight(), before);
    }

    #[test]
    fn restart_resets_everything() {
        let mut e = WeighingEngine::new(WeighingConfig::default());
        e.start(0.0);
        for i in 0..120 {
            frame(&mut e, i as f64 / 60.0, 5.0);
        }
        e.restart(10.0);
        assert!(e.is_listening());
        assert_eq!(e.history_len(), 0);
        assert_eq!(e.live_weight(), 0.0);
    }
}
