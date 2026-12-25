use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{Tx, Waker};
use trackweight_core::{TouchSample, WeighingEngine};
use trackweight_sensor::{DeviceInfo, Sensor};

/// Samples kept in the live trace: five seconds at 30 Hz.
pub const TRACE_LEN: usize = 150;
const TRACE_STEP: f64 = 1.0 / 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Scale,
    Debug,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

pub struct State {
    pub engine: WeighingEngine,
    pub tab: Tab,
    pub theme: ThemeMode,
    pub devices: Vec<DeviceInfo>,
    pub device_id: Option<String>,
    pub sensor: Option<Sensor>,
    pub sensor_error: Option<String>,
    frames: Arc<Mutex<VecDeque<Vec<TouchSample>>>>,
    waker: Option<Waker>,
    pub last_frame: Vec<TouchSample>,
    pub frames_seen: u64,
    pub now: f64,
    pub demo: bool,
    /// Simulated pressure for the demo scene, in grams.
    pub demo_peak: f32,
    /// Rolling weight history for the trace strip, oldest first.
    pub trace: VecDeque<f32>,
    next_trace_at: f64,
    /// Motion response to the speed of weight change.
    pub impact: Impact,
    /// Highest sample in the trace window, and when it last went up (for the peak flash).
    pub peak: f32,
    pub peak_at: f64,
}

/// How quickly the live weight is changing, in g/s: a smoothed velocity.
const VEL_TAU: f32 = 0.045;
const QUAKE_ONSET: f32 = 8.0;
const QUAKE_FULL: f32 = 60.0;
const QUAKE_MAX: f32 = 10.0;
const QUAKE_DECAY: f32 = 0.26;
/// The tremor starts at a 1 kg load and gets stronger above it.
const QUAKE_MIN_WEIGHT: f32 = 1000.0;
/// Intensity added per extra kilogram over the 1 kg start, capped at 1.5 steps (+120 %).
const QUAKE_BOOST_STEP: f32 = 0.8;
const QUAKE_BOOST_MAX: f32 = 1.5;
/// Largest sideways travel in points, so the shaken plate stays inside the window.
const QUAKE_MAX_TRAVEL: f32 = 12.0;
const DIP_ONSET: f32 = 10.0;
const DIP_FULL: f32 = 90.0;
const DIP_MAX: f32 = 7.0;
const DIP_LIFE: f32 = 1.1;
const STRETCH_FULL: f32 = 90.0;
const STRETCH_MAX: f32 = 0.04;
/// How long a shockwave ring from a strike or a drop lives, in seconds.
pub const RIPPLE_LIFE: f32 = 0.55;

/// A shockwave ring emitted when a strike or a drop begins.
#[derive(Debug, Clone, Copy)]
pub struct Ripple {
    /// Time on the impact clock when it started.
    pub born: f32,
    /// 0.35..=1: bigger strikes throw a wider, stronger ring.
    pub strength: f32,
}

/// Motion driven by how fast the live weight changes. A quick increase strikes the
/// instrument like a tremor and rattles the plate; a quick decrease lets it dip and
/// settle on a damped bounce; slow change only leans the readout in the direction of
/// travel, in proportion to speed. Strikes and drops also emit a ripple for the trace.
#[derive(Default)]
pub struct Impact {
    last_w: f32,
    last_t: f64,
    started: bool,
    now: f32,
    vel: f32,
    quake: f32,
    dip: f32,
    dip_at: f32,
    ripples: Vec<Ripple>,
    drive: f32,
    fall: f32,
}

impl Impact {
    /// Advances the response to `weight` at time `t`. Returns whether anything is
    /// still moving and the view should redraw.
    pub fn step(&mut self, weight: f32, t: f64) -> bool {
        let dt = (t - self.last_t).max(0.0) as f32;
        let raw = if self.started && dt > 0.0 {
            if dt > 0.25 {
                0.0
            } else {
                ((weight - self.last_w) / dt).clamp(-600.0, 600.0)
            }
        } else {
            0.0
        };
        self.started = true;
        self.last_w = weight;
        self.last_t = t;
        self.now = t as f32;

        let k = 1.0 - (-dt / VEL_TAU).exp();
        self.vel += (raw - self.vel) * k;

        let decay = (-dt / QUAKE_DECAY).exp();
        self.quake = (self.quake * decay).max(quake_for(self.vel, weight));
        if self.quake < 0.05 {
            self.quake = 0.0;
        }

        let fall = dip_for(self.vel);
        if fall > self.dip {
            self.dip = fall;
            self.dip_at = self.now;
        }
        if self.dip > 0.0 && self.now - self.dip_at >= DIP_LIFE {
            self.dip = 0.0;
        }

        // Shockwave rings: one when a strike begins, one when a drop begins.
        let drive = drive_for(self.vel, weight);
        if drive > 0.22 && self.drive <= 0.22 {
            let strength = (0.35 + 0.65 * (drive / (1.0 + QUAKE_BOOST_STEP * QUAKE_BOOST_MAX)).clamp(0.0, 1.0))
                .clamp(0.35, 1.0);
            self.ripples.push(Ripple {
                born: self.now,
                strength,
            });
        }
        self.drive = drive;
        let fall = dip_for(self.vel);
        if fall > 0.6 && self.fall <= 0.6 {
            self.ripples.push(Ripple {
                born: self.now,
                strength: 0.55,
            });
        }
        self.fall = fall;
        self.ripples.retain(|r| self.now - r.born < RIPPLE_LIFE);

        self.active()
    }

    fn active(&self) -> bool {
        self.quake > 0.0 || self.dip > 0.0 || self.vel.abs() > 0.3 || !self.ripples.is_empty()
    }

    /// Smoothed rate of weight change in g/s (positive while gaining).
    pub fn speed(&self) -> f32 {
        self.vel
    }

    /// Impact clock, in seconds.
    pub fn time(&self) -> f32 {
        self.now
    }

    /// Current tremor as a fraction of the base strike amplitude (0 quiet, capped at 1).
    pub fn tremor(&self) -> f32 {
        (self.quake / QUAKE_MAX).clamp(0.0, 1.0)
    }

    /// Shockwave rings still alive.
    pub fn ripples(&self) -> &[Ripple] {
        &self.ripples
    }

    /// Plate transform as `(dx, dy, rotation)` in points and radians.
    pub fn plate(&self) -> (f32, f32, f32) {
        let t = self.now;
        let amp = self.quake.min(QUAKE_MAX_TRAVEL);
        let dx = amp * ((t * 81.0).sin() * 0.78 + (t * 127.0).sin() * 0.22);
        let dy = amp * 0.55 * (t * 67.0 + 0.9).sin() + self.dip_offset();
        // Travel saturates first; above that, extra intensity comes out as a deeper tilt.
        let rot = self.quake * 0.0006 * (t * 53.0 + 0.4).sin();
        (dx, dy, rot)
    }

    /// Vertical dip of the settle bounce after a quick decrease.
    fn dip_offset(&self) -> f32 {
        if self.dip <= 0.0 {
            return 0.0;
        }
        let age = (self.now - self.dip_at).clamp(0.0, DIP_LIFE);
        self.dip * (-age / 0.22).exp() * (age * std::f32::consts::TAU * 4.6).sin()
    }

    /// Vertical squash-and-stretch: positive while the weight rises, negative while
    /// it falls, bounded to a few percent.
    pub fn stretch(&self) -> f32 {
        (self.vel / STRETCH_FULL).clamp(-1.0, 1.0) * STRETCH_MAX
    }
}

/// Strike strength before the base amplitude: 0 below 1 kg or the onset speed, up to
/// `1 + QUAKE_BOOST_STEP * QUAKE_BOOST_MAX` for a heavy slam.
fn drive_for(vel: f32, weight: f32) -> f32 {
    if weight < QUAKE_MIN_WEIGHT {
        return 0.0;
    }
    let over = ((weight - QUAKE_MIN_WEIGHT) / QUAKE_MIN_WEIGHT).clamp(0.0, QUAKE_BOOST_MAX);
    let boost = 1.0 + QUAKE_BOOST_STEP * over;
    let drive = ((vel - QUAKE_ONSET) / (QUAKE_FULL - QUAKE_ONSET)).clamp(0.0, 1.0);
    boost * drive
}

fn quake_for(vel: f32, weight: f32) -> f32 {
    QUAKE_MAX * drive_for(vel, weight)
}

fn dip_for(vel: f32) -> f32 {
    let drive = ((-vel - DIP_ONSET) / (DIP_FULL - DIP_ONSET)).clamp(0.0, 1.0);
    DIP_MAX * drive
}

impl State {
    pub fn new() -> Self {
        Self {
            engine: WeighingEngine::default(),
            tab: Tab::Scale,
            theme: ThemeMode::System,
            devices: Vec::new(),
            device_id: None,
            sensor: None,
            sensor_error: None,
            frames: Arc::new(Mutex::new(VecDeque::new())),
            waker: None,
            last_frame: Vec::new(),
            frames_seen: 0,
            now: 0.0,
            demo: false,
            demo_peak: 7.0,
            trace: VecDeque::with_capacity(TRACE_LEN),
            next_trace_at: 0.0,
            impact: Impact::default(),
            peak: 0.0,
            peak_at: -10.0,
        }
    }

    fn start_sensor(&mut self) {
        if self.demo || self.sensor.is_some() {
            return;
        }
        let queue = Arc::clone(&self.frames);
        let waker = self.waker.clone();
        match Sensor::start(self.device_id.as_deref(), move |samples| {
            if let Ok(mut guard) = queue.lock() {
                if guard.len() < 64 {
                    guard.push_back(samples.to_vec());
                }
            }
            if let Some(wake) = &waker {
                wake();
            }
        }) {
            Ok(sensor) => {
                self.sensor = Some(sensor);
                self.sensor_error = None;
            }
            Err(error) => self.sensor_error = Some(error.to_string()),
        }
    }

    fn demo_pressure(&self, now: f64) -> f32 {
        if now < 1.0 {
            0.0
        } else if now < 5.5 {
            self.demo_peak
        } else {
            0.0
        }
    }
}

pub fn setup(s: &mut State, waker: Waker) {
    s.waker = Some(waker);
    match Sensor::available_devices() {
        Ok(devices) => {
            s.device_id = devices.first().map(|d| d.device_id.clone());
            s.devices = devices;
        }
        Err(error) => s.sensor_error = Some(error.to_string()),
    }
    s.start_sensor();
}

pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    s.now = t;
    let mut changed = false;
    let mut arrived = false;

    if !s.engine.is_listening() {
        s.engine.start(t);
        changed = true;
    }

    if s.demo {
        let pressure = s.demo_pressure(t);
        let frame = vec![TouchSample::from_pressure(pressure)];
        s.last_frame = frame.clone();
        s.frames_seen = s.frames_seen.wrapping_add(1);
        arrived = true;
        if s.engine.on_touch_frame(t, &frame) {
            changed = true;
        }
    } else if let Ok(mut guard) = s.frames.lock() {
        while let Some(frame) = guard.pop_front() {
            s.last_frame = frame.clone();
            s.frames_seen = s.frames_seen.wrapping_add(1);
            arrived = true;
            if s.engine.on_touch_frame(t, &frame) {
                changed = true;
            }
        }
    }

    let before_weight = s.engine.live_weight();
    let before_zero = s.engine.zero_offset();
    if s.engine.tick(t) {
        changed = true;
    }
    if s.engine.live_weight() != before_weight || s.engine.zero_offset() != before_zero {
        changed = true;
    }

    if s.impact.step(s.engine.live_weight(), t) {
        changed = true;
    }

    if t >= s.next_trace_at {
        // Sample at 30 Hz so the strip spans five seconds; after a stall, fill the gap
        // with the current reading instead of leaving a hole.
        let steps = (((t - s.next_trace_at) / TRACE_STEP).floor() as u64 + 1)
            .min(TRACE_LEN as u64);
        let weight = s.engine.live_weight();
        for _ in 0..steps {
            if s.trace.len() == TRACE_LEN {
                s.trace.pop_front();
            }
            s.trace.push_back(weight);
        }
        s.next_trace_at += steps as f64 * TRACE_STEP;
        let peak = s.trace.iter().copied().fold(0.0_f32, f32::max);
        if peak >= 0.05 && (peak * 10.0).round() > (s.peak * 10.0).round() {
            s.peak_at = t;
        }
        s.peak = peak;
        changed = true;
    }

    tx.wake_after(Duration::from_millis(16));
    changed || (arrived && s.tab == Tab::Debug)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn steady_weight_stays_still() {
        let mut impact = Impact::default();
        let mut t = 0.0;
        for _ in 0..60 {
            impact.step(5.0, t);
            t += DT;
        }
        assert_eq!(impact.plate(), (0.0, 0.0, 0.0));
        assert_eq!(impact.stretch(), 0.0);
        assert!(!impact.step(5.0, t));
    }

    #[test]
    fn slow_change_only_leans_the_readout() {
        let mut impact = Impact::default();
        let mut t = 0.0;
        for i in 0..120 {
            impact.step(i as f32 * 0.01, t);
            t += DT;
        }
        assert_eq!(impact.quake, 0.0);
        assert_eq!(impact.dip, 0.0);
        assert!(impact.stretch() > 0.0 && impact.stretch() < 0.005);
        assert_eq!(impact.plate(), (0.0, 0.0, 0.0));
    }

    #[test]
    fn quick_increase_rattles_the_plate_then_rests() {
        let mut impact = Impact::default();
        let mut t = 0.0;
        for _ in 0..30 {
            impact.step(0.0, t);
            t += DT;
        }
        let mut peak = 0.0_f32;
        let mut max_dx = 0.0_f32;
        for i in 1..=6 {
            impact.step(1200.0 * i as f32 / 6.0, t);
            t += DT;
            peak = peak.max(impact.quake);
        }
        assert!(peak > 4.0, "quake peak = {peak}");
        for _ in 0..30 {
            impact.step(1200.0, t);
            t += DT;
            max_dx = max_dx.max(impact.plate().0.abs());
        }
        assert!(max_dx > 2.0, "max shake = {max_dx}");
        for _ in 0..180 {
            impact.step(1200.0, t);
            t += DT;
        }
        assert_eq!(impact.plate(), (0.0, 0.0, 0.0));
        assert!(!impact.step(1200.0, t));
    }

    #[test]
    fn quake_waits_for_a_kilogram() {
        let mut impact = Impact::default();
        let mut t = 0.0;
        for _ in 0..30 {
            impact.step(0.0, t);
            t += DT;
        }
        for i in 1..=6 {
            impact.step(900.0 * i as f32 / 6.0, t);
            t += DT;
            assert_eq!(impact.quake, 0.0, "no quake below 1 kg");
        }
        assert!(impact.stretch() > 0.0);
        assert_eq!(impact.plate().0, 0.0);
    }

    #[test]
    fn heavier_load_shakes_harder() {
        fn peak_for(target: f32) -> f32 {
            let mut impact = Impact::default();
            let mut t = 0.0;
            for _ in 0..30 {
                impact.step(0.0, t);
                t += DT;
            }
            let mut peak = 0.0_f32;
            for i in 1..=6 {
                impact.step(target * i as f32 / 6.0, t);
                t += DT;
                peak = peak.max(impact.quake);
            }
            for _ in 0..30 {
                impact.step(target, t);
                t += DT;
                peak = peak.max(impact.quake);
            }
            peak
        }
        let one = peak_for(1000.0);
        let two = peak_for(2000.0);
        assert!(one > 5.0, "1 kg quake = {one}");
        assert!(two > one * 1.5, "1 kg = {one}, 2 kg = {two}");
    }

    #[test]
    fn quick_drop_dips_and_settles() {
        let mut impact = Impact::default();
        let mut t = 0.0;
        for _ in 0..60 {
            impact.step(7.0, t);
            t += DT;
        }
        impact.step(0.0, t);
        t += DT;
        assert_eq!(impact.quake, 0.0);
        assert!(impact.dip > 0.0);
        let mut max_dy = 0.0_f32;
        for _ in 0..90 {
            impact.step(0.0, t);
            t += DT;
            max_dy = max_dy.max(impact.plate().1);
        }
        assert!(max_dy > 3.0 && max_dy < 9.0, "dip = {max_dy}");
        for _ in 0..120 {
            impact.step(0.0, t);
            t += DT;
        }
        assert_eq!(impact.plate(), (0.0, 0.0, 0.0));
        assert!(!impact.step(0.0, t));
    }
}
