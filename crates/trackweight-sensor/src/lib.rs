//! macOS Force Touch trackpad adapter for TrackWeight.
//!
//! Reads Force Touch contacts from the system `MultitouchSupport.framework`
//! through `dlopen`/`dlsym`. All `unsafe` FFI is confined to this crate;
//! callers receive plain Rust values.

pub use trackweight_core::TouchSample;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{DeviceInfo, Sensor, SensorError};

#[cfg(not(target_os = "macos"))]
mod unsupported {
    use super::TouchSample;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DeviceInfo {
        pub device_id: String,
        pub device_name: String,
        pub family_id: i32,
        pub is_built_in: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum SensorError {
        UnsupportedHost,
    }

    impl std::fmt::Display for SensorError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "the trackpad sensor is only available on macOS")
        }
    }

    impl std::error::Error for SensorError {}

    pub struct Sensor;

    impl Sensor {
        pub fn available_devices() -> Result<Vec<DeviceInfo>, SensorError> {
            Err(SensorError::UnsupportedHost)
        }

        pub fn start<F>(_device_id: Option<&str>, _on_frame: F) -> Result<Self, SensorError>
        where
            F: FnMut(&[TouchSample]) + Send + 'static,
        {
            Err(SensorError::UnsupportedHost)
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub use unsupported::{DeviceInfo, Sensor, SensorError};
