/// One touch contact read from the Force Touch trackpad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchSample {
    pub id: i32,
    pub pos_x: f32,
    pub pos_y: f32,
    /// Total pressure reported with the touch.
    pub total: f32,
    /// Pressure for this contact; the scale streams this value.
    pub pressure: f32,
    pub major_axis: f32,
    pub minor_axis: f32,
    pub angle: f32,
    pub density: f32,
    /// Contact state value reported with the touch.
    pub state: u8,
    /// Device timestamp in seconds.
    pub timestamp: f64,
}

impl TouchSample {
    /// Convenience constructor for tests and fixtures: only `pressure` is used by
    /// the weighing algorithm.
    pub fn from_pressure(pressure: f32) -> Self {
        Self {
            id: 0,
            pos_x: 0.0,
            pos_y: 0.0,
            total: 0.0,
            pressure,
            major_axis: 0.0,
            minor_axis: 0.0,
            angle: 0.0,
            density: 0.0,
            state: 4,
            timestamp: 0.0,
        }
    }
}
