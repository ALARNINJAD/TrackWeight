use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr;
use std::sync::{Mutex, OnceLock};

use trackweight_core::TouchSample;

const FRAMEWORK_PATH: &CStr =
    c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport";
const RTLD_NOW: c_int = 2;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;

    fn CFArrayGetCount(array: *const c_void) -> isize;
    fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
    fn CFRelease(value: *const c_void);
    fn CFRetain(value: *const c_void) -> *const c_void;
}

/// Trackpad touch record (`MTTouch`), 0x60 bytes, as delivered by the
/// MultitouchSupport framework callback.
#[repr(C)]
#[derive(Clone, Copy)]
struct MtTouch {
    _unknown_00: [u8; 8],
    timestamp: f64,
    identifier: i32,
    state: i32,
    _unknown_18: [u8; 8],
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    total: f32,
    pressure: f32,
    angle: f32,
    minor_axis: f32,
    major_axis: f32,
    _unknown_44: [u8; 0x18],
    density: f32,
}

const _: () = assert!(std::mem::size_of::<MtTouch>() == 0x60);
const _: () = assert!(std::mem::offset_of!(MtTouch, timestamp) == 0x08);
const _: () = assert!(std::mem::offset_of!(MtTouch, identifier) == 0x10);
const _: () = assert!(std::mem::offset_of!(MtTouch, state) == 0x14);
const _: () = assert!(std::mem::offset_of!(MtTouch, pos_x) == 0x20);
const _: () = assert!(std::mem::offset_of!(MtTouch, pressure) == 0x34);
const _: () = assert!(std::mem::offset_of!(MtTouch, angle) == 0x38);
const _: () = assert!(std::mem::offset_of!(MtTouch, minor_axis) == 0x3c);
const _: () = assert!(std::mem::offset_of!(MtTouch, major_axis) == 0x40);
const _: () = assert!(std::mem::offset_of!(MtTouch, density) == 0x5c);

type DeviceRef = *const c_void;
type FrameCallback = extern "C" fn(*const u32, *const MtTouch, c_int, c_int, f64);

type MtDeviceCreateList = unsafe extern "C" fn() -> *const c_void;
type MtDeviceCreateDefault = unsafe extern "C" fn() -> DeviceRef;
type MtDeviceRelease = unsafe extern "C" fn(DeviceRef);
type MtDeviceStart = unsafe extern "C" fn(DeviceRef, c_int) -> c_int;
type MtDeviceStop = unsafe extern "C" fn(DeviceRef) -> c_int;
type MtDeviceIsRunning = unsafe extern "C" fn(DeviceRef) -> bool;
type MtDeviceGetDeviceId = unsafe extern "C" fn(DeviceRef, *mut u64) -> c_int;
type MtDeviceGetFamilyId = unsafe extern "C" fn(DeviceRef, *mut i32) -> c_int;
type MtDeviceIsBuiltIn = unsafe extern "C" fn(DeviceRef) -> bool;
type MtDeviceGetSensorDimensions = unsafe extern "C" fn(DeviceRef, *mut i32, *mut i32) -> c_int;
type MtRegisterContactFrameCallback = unsafe extern "C" fn(DeviceRef, FrameCallback) -> c_int;
type MtUnregisterContactFrameCallback = unsafe extern "C" fn(DeviceRef, FrameCallback) -> c_int;

struct Api {
    create_list: Option<MtDeviceCreateList>,
    create_default: MtDeviceCreateDefault,
    release: MtDeviceRelease,
    start: MtDeviceStart,
    stop: MtDeviceStop,
    is_running: MtDeviceIsRunning,
    get_device_id: MtDeviceGetDeviceId,
    get_family_id: MtDeviceGetFamilyId,
    is_built_in: MtDeviceIsBuiltIn,
    get_sensor_dimensions: MtDeviceGetSensorDimensions,
    register_callback: MtRegisterContactFrameCallback,
    unregister_callback: MtUnregisterContactFrameCallback,
}

unsafe impl Send for Api {}
unsafe impl Sync for Api {}

static API: OnceLock<Result<Api, SensorError>> = OnceLock::new();

unsafe fn symbol<T: Copy>(handle: *mut c_void, name: &CStr) -> Option<T> {
    let ptr = unsafe { dlsym(handle, name.as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&ptr) })
    }
}

unsafe fn load_api() -> Result<Api, SensorError> {
    let handle = unsafe { dlopen(FRAMEWORK_PATH.as_ptr(), RTLD_NOW) };
    if handle.is_null() {
        return Err(SensorError::LoadFailed(
            "MultitouchSupport.framework could not be loaded".to_string(),
        ));
    }
    macro_rules! required {
        ($name:literal) => {{
            let name = CString::new($name).expect("symbol name");
            unsafe { symbol(handle, &name) }
                .ok_or_else(|| SensorError::LoadFailed(format!("missing symbol {}", $name)))?
        }};
    }
    Ok(Api {
        create_list: {
            let name = CString::new("MTDeviceCreateList").expect("symbol name");
            unsafe { symbol(handle, &name) }
        },
        create_default: required!("MTDeviceCreateDefault"),
        release: required!("MTDeviceRelease"),
        start: required!("MTDeviceStart"),
        stop: required!("MTDeviceStop"),
        is_running: required!("MTDeviceIsRunning"),
        get_device_id: required!("MTDeviceGetDeviceID"),
        get_family_id: required!("MTDeviceGetFamilyID"),
        is_built_in: required!("MTDeviceIsBuiltIn"),
        get_sensor_dimensions: required!("MTDeviceGetSensorDimensions"),
        register_callback: required!("MTRegisterContactFrameCallback"),
        unregister_callback: required!("MTUnregisterContactFrameCallback"),
    })
}

fn api() -> Result<&'static Api, SensorError> {
    match API.get_or_init(|| unsafe { load_api() }) {
        Ok(api) => Ok(api),
        Err(error) => Err(error.clone()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorError {
    LoadFailed(String),
    DeviceNotFound(String),
    StartFailed(String),
}

impl std::fmt::Display for SensorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SensorError::LoadFailed(detail) => {
                write!(f, "trackpad framework unavailable: {detail}")
            }
            SensorError::DeviceNotFound(device) => {
                write!(f, "trackpad device not found: {device}")
            }
            SensorError::StartFailed(detail) => {
                write!(f, "could not start trackpad capture: {detail}")
            }
        }
    }
}

impl std::error::Error for SensorError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub device_id: String,
    pub device_name: String,
    pub family_id: i32,
    pub is_built_in: bool,
}

unsafe fn device_id_of(api: &Api, device: DeviceRef) -> Option<u64> {
    let mut id: u64 = 0;
    let code = unsafe { (api.get_device_id)(device, &mut id) };
    (code == 0).then_some(id)
}

unsafe fn device_info(api: &Api, device: DeviceRef) -> DeviceInfo {
    let id = unsafe { device_id_of(api, device) };
    let mut family_id: i32 = 0;
    let _ = unsafe { (api.get_family_id)(device, &mut family_id) };
    let is_built_in = unsafe { (api.is_built_in)(device) };
    DeviceInfo {
        device_id: id
            .map(|v| v.to_string())
            .unwrap_or_else(|| "Unknown".into()),
        device_name: if is_built_in && matches!(family_id, 0x62..=0x68 | 0x6d | 0x6e) {
            "MacBook Trackpad".into()
        } else {
            unsafe { device_name_for(api, device, family_id) }
        },
        family_id,
        is_built_in,
    }
}

unsafe fn device_name_for(api: &Api, device: DeviceRef, family: i32) -> String {
    match family {
        0x62..=0x68 | 0x6d => return "MacBook Trackpad".into(),
        0x69 => return "Touch Bar".into(),
        0x70 | 0x71 => return "Magic Mouse".into(),
        0x80..=0x82 => return "Magic Trackpad".into(),
        _ => {}
    }
    let mut width: i32 = 0;
    let mut height: i32 = 0;
    let _ = unsafe { (api.get_sensor_dimensions)(device, &mut width, &mut height) };
    if (width >= 1001 && height <= 99) || (height >= 21 && width >= 51 && width > height) {
        format!("Unknown Trackpad (FamilyID: {family})")
    } else if height < 21 || width < 51 || width <= height {
        format!("Unknown Device (FamilyID: {family})")
    } else {
        format!("Unknown Touch Bar (FamilyID: {family})")
    }
}

type FrameSink = Box<dyn FnMut(&[TouchSample]) + Send>;

static SINK: Mutex<Option<FrameSink>> = Mutex::new(None);

extern "C" fn frame_callback(
    _device_id: *const u32,
    touches: *const MtTouch,
    count: c_int,
    _frame: c_int,
    _timestamp: f64,
) {
    if touches.is_null() || count <= 0 {
        return;
    }
    let count = count as usize;
    let raw = unsafe { std::slice::from_raw_parts(touches, count) };
    let samples: Vec<TouchSample> = raw
        .iter()
        .map(|t| TouchSample {
            id: t.identifier,
            pos_x: t.pos_x,
            pos_y: t.pos_y,
            total: t.total,
            pressure: t.pressure,
            major_axis: t.major_axis,
            minor_axis: t.minor_axis,
            angle: t.angle,
            density: t.density,
            state: t.state.clamp(0, u8::MAX as i32) as u8,
            timestamp: t.timestamp,
        })
        .collect();
    if let Ok(mut guard) = SINK.lock()
        && let Some(sink) = guard.as_mut()
    {
        sink(&samples);
    }
}

/// An active capture session. Stops and unregisters the callback on drop.
pub struct Sensor {
    api: &'static Api,
    device: DeviceRef,
    active: bool,
}

unsafe impl Send for Sensor {}

impl Sensor {
    /// Enumerate trackpad-like devices. Uses `MTDeviceCreateList`, falling back to
    /// `MTDeviceCreateDefault` when the list is unavailable or empty.
    pub fn available_devices() -> Result<Vec<DeviceInfo>, SensorError> {
        let api = api()?;
        let mut devices = Vec::new();
        if let Some(create_list) = api.create_list {
            let list = unsafe { create_list() };
            if !list.is_null() {
                let count = unsafe { CFArrayGetCount(list) };
                for index in 0..count {
                    let device = unsafe { CFArrayGetValueAtIndex(list, index) };
                    if !device.is_null() {
                        devices.push(unsafe { device_info(api, device) });
                    }
                }
                unsafe { CFRelease(list) };
            }
        }
        if devices.is_empty() {
            let device = unsafe { (api.create_default)() };
            if !device.is_null() {
                devices.push(unsafe { device_info(api, device) });
                unsafe { (api.release)(device) };
            }
        }
        Ok(devices)
    }

    /// Start receiving touch frames. `device_id = None` selects the first device.
    pub fn start<F>(device_id: Option<&str>, on_frame: F) -> Result<Self, SensorError>
    where
        F: FnMut(&[TouchSample]) + Send + 'static,
    {
        let api = api()?;
        let device = unsafe { Self::find_device(api, device_id) }?;
        {
            let mut guard = SINK
                .lock()
                .map_err(|_| SensorError::StartFailed("sensor sink lock poisoned".to_string()))?;
            *guard = Some(Box::new(on_frame));
        }
        // The shipped framework ignores the integer returned by both private calls
        // and checks the device running state instead.
        let _reg = unsafe { (api.register_callback)(device, frame_callback) };
        let _started = unsafe { (api.start)(device, 0) };
        if !unsafe { (api.is_running)(device) } {
            unsafe {
                (api.unregister_callback)(device, frame_callback);
                (api.release)(device);
            }
            return Err(SensorError::StartFailed(
                "device did not enter the running state".to_string(),
            ));
        }
        Ok(Self {
            api,
            device,
            active: true,
        })
    }

    unsafe fn find_device(api: &Api, device_id: Option<&str>) -> Result<DeviceRef, SensorError> {
        let wanted = device_id.filter(|s| !s.is_empty() && *s != "Unknown");
        if let Some(create_list) = api.create_list {
            let list = unsafe { create_list() };
            if !list.is_null() {
                let count = unsafe { CFArrayGetCount(list) };
                let mut fallback: Option<DeviceRef> = None;
                for index in 0..count {
                    let device = unsafe { CFArrayGetValueAtIndex(list, index) };
                    if device.is_null() {
                        continue;
                    }
                    if fallback.is_none() {
                        fallback = Some(device);
                    }
                    let id = unsafe { device_id_of(api, device) };
                    let matches = match (wanted, id) {
                        (Some(expected), Some(actual)) => expected == actual.to_string(),
                        (None, _) => true,
                        _ => false,
                    };
                    if matches {
                        let device = unsafe { Self::retain_from_list(api, device) };
                        unsafe { CFRelease(list) };
                        return Ok(device);
                    }
                }
                let chosen = fallback;
                if let Some(device) = chosen {
                    let device = unsafe { Self::retain_from_list(api, device) };
                    unsafe { CFRelease(list) };
                    if let Some(expected) = wanted {
                        return Err(SensorError::DeviceNotFound(expected.to_string()));
                    }
                    return Ok(device);
                }
                unsafe { CFRelease(list) };
            }
        }
        if let Some(expected) = wanted {
            return Err(SensorError::DeviceNotFound(expected.to_string()));
        }
        let device = unsafe { (api.create_default)() };
        if device.is_null() {
            Err(SensorError::DeviceNotFound("default device".to_string()))
        } else {
            Ok(device)
        }
    }

    /// Retain a device reference taken from an owned `MTDeviceCreateList` array
    /// before releasing the array.
    unsafe fn retain_from_list(_api: &Api, device: DeviceRef) -> DeviceRef {
        unsafe { CFRetain(device) }
    }
}

impl Drop for Sensor {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        unsafe {
            if (self.api.is_running)(self.device) {
                (self.api.unregister_callback)(self.device, frame_callback);
                let _ = (self.api.stop)(self.device);
            } else {
                (self.api.unregister_callback)(self.device, frame_callback);
            }
            (self.api.release)(self.device);
        }
        if let Ok(mut guard) = SINK.lock() {
            *guard = None;
        }
        let _ = ptr::null::<c_void>();
    }
}
