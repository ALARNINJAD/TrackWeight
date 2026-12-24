use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{ColorScheme, Tx, Waker};
use trackweight_core::{TouchSample, WeighingEngine};
use trackweight_sensor::{DeviceInfo, Sensor};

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

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "Auto",
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
        }
    }

    pub fn scheme(self) -> ColorScheme {
        match self {
            ThemeMode::System => ColorScheme::System,
            ThemeMode::Light => ColorScheme::Light,
            ThemeMode::Dark => ColorScheme::Dark,
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        }
    }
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
            7.0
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

    tx.wake_after(Duration::from_millis(16));
    changed || (arrived && s.tab == Tab::Debug)
}
