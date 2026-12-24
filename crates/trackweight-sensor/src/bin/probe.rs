//! Trackpad diagnostic probe: lists devices and prints raw touch frames for a
//! few seconds. Run on a MacBook: `cargo run -p trackweight-sensor --bin probe -- 5`.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

fn main() {
    match trackweight_sensor::Sensor::available_devices() {
        Ok(devices) => {
            println!("devices: {}", devices.len());
            for d in &devices {
                println!(
                    "  id={} name={} family={} built_in={}",
                    d.device_id, d.device_name, d.family_id, d.is_built_in
                );
            }
            if let Some(first) = devices.first() {
                run_capture(Some(&first.device_id));
            }
        }
        Err(e) => {
            eprintln!("device enumeration failed: {e}");
            // Still try to start the default device.
            run_capture(None);
        }
    }
}

fn run_capture(device_id: Option<&str>) {
    let seconds: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let frames = Arc::new(AtomicU64::new(0));
    let frames_cb = Arc::clone(&frames);
    let sensor = match trackweight_sensor::Sensor::start(device_id, move |samples| {
        let n = frames_cb.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 25 {
            for s in samples {
                println!(
                    "frame {n}: id={} state={} pressure={:.3} total={:.3} pos=({:.3},{:.3}) major={:.3} minor={:.3} density={:.3} ts={:.3}",
                    s.id,
                    s.state,
                    s.pressure,
                    s.total,
                    s.pos_x,
                    s.pos_y,
                    s.major_axis,
                    s.minor_axis,
                    s.density,
                    s.timestamp
                );
            }
        }
    }) {
        Ok(sensor) => sensor,
        Err(e) => {
            eprintln!("capture failed: {e}");
            return;
        }
    };
    println!("capturing for {seconds}s — touch the trackpad now...");
    std::thread::sleep(Duration::from_secs(seconds));
    drop(sensor);
    println!(
        "done: {} frames with touches",
        frames.load(Ordering::Relaxed)
    );
}
