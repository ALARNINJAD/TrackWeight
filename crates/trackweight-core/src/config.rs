/// Configuration for the continuous streaming scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeighingConfig {
    /// Number of raw pressure samples kept in the rolling mean history.
    pub history_size: usize,
    /// No sensor frames for this long is treated as zero pressure.
    pub idle_sample_timeout: f64,
    /// Display smoothing factor per sample (0..=1).
    pub smoothing: f32,
    /// Raw readings at or below baseline + this band count as lifted off
    /// (auto-zero baseline tracks them directly).
    pub lift_band: f32,
}

impl Default for WeighingConfig {
    fn default() -> Self {
        Self {
            history_size: 10,
            idle_sample_timeout: 0.15,
            smoothing: 0.2,
            lift_band: 1.5,
        }
    }
}
