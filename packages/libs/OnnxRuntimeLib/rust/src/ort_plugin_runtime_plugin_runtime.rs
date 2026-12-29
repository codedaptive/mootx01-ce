use std::collections::BTreeMap;
use std::ffi::{c_char, CStr, CString};
use std::path::Path;
use std::ptr;

use ort::environment::get_environment;
use ort::error::status_to_result;
use ort::sys::{OrtEnv, OrtEpDevice, OrtHardwareDevice};
use ort::AsPointer;

use crate::device_type_from_raw::device_type_from_raw;
use crate::ep_device_summary::EpDeviceSummary;
use crate::ort_plugin_runtime::OrtPluginRuntime;
use crate::ort_status::ort_status;
use crate::plugin_runtime::PluginRuntime;
use crate::require_loaded::require_loaded;
use crate::runtime_state::STATE;
use crate::OnnxRuntimeError;

type RawHardwareDeviceType = unsafe extern "system" fn(*const OrtHardwareDevice) -> i32;

impl PluginRuntime for OrtPluginRuntime<'_> {
    fn register_library(&mut self, registration_name: &str, path: &Path) -> Result<(), OnnxRuntimeError> {
        let env = environment()?;
        let name = c_string(registration_name)?;
        let path = ort_path(path)?;
        // SAFETY: `env` is the committed process environment, which ort keeps for the process; `name` and `path` are NUL-terminated and outlive the call.
        unsafe { status_to_result((ort::api().RegisterExecutionProviderLibrary)(env, name.as_ptr(), path.as_ptr())) }
            .map_err(ort_status)
    }

    fn ep_devices(&self) -> Result<Vec<EpDeviceSummary>, OnnxRuntimeError> {
        device_pointers(environment()?)?.into_iter().map(summary).collect()
    }

    fn append_device(&mut self, device_index: usize, options: &BTreeMap<String, String>) -> Result<(), OnnxRuntimeError> {
        let env = environment()?;
        let device = *device_pointers(env)?
            .get(device_index)
            .ok_or(OnnxRuntimeError::NoEpDeviceAtIndex(device_index))?;
        let keys = options.keys().map(|key| c_string(key)).collect::<Result<Vec<_>, _>>()?;
        let values = options.values().map(|value| c_string(value)).collect::<Result<Vec<_>, _>>()?;
        let key_pointers: Vec<*const c_char> = keys.iter().map(|key| key.as_ptr()).collect();
        let value_pointers: Vec<*const c_char> = values.iter().map(|value| value.as_ptr()).collect();
        // SAFETY: the session options pointer is live for the `&mut` borrow of the builder; `env` is the process environment that owns `device`; the key and value arrays each hold `options.len()` NUL-terminated strings that `keys` and `values` keep alive through the call.
        unsafe {
            status_to_result((ort::api().SessionOptionsAppendExecutionProvider_V2)(
                self.builder.ptr_mut(),
                env,
                &device,
                1,
                key_pointers.as_ptr(),
                value_pointers.as_ptr(),
                options.len(),
            ))
        }
        .map_err(ort_status)
    }
}

fn environment() -> Result<*mut OrtEnv, OnnxRuntimeError> {
    require_loaded(&STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))?;
    Ok(get_environment().map_err(ort_status)?.ptr().cast_mut())
}

fn device_pointers(env: *mut OrtEnv) -> Result<Vec<*const OrtEpDevice>, OnnxRuntimeError> {
    let mut devices: *const *const OrtEpDevice = ptr::null();
    let mut count = 0usize;
    // SAFETY: `env` is the committed process environment and both out-pointers are valid for one write each.
    unsafe { status_to_result((ort::api().GetEpDevices)(env, &mut devices, &mut count)) }.map_err(ort_status)?;
    if devices.is_null() {
        return Ok(Vec::new());
    }
    // SAFETY: ORT returned an array of `count` device pointers that the environment owns and keeps while it lives; they are copied out here and never freed.
    Ok(unsafe { std::slice::from_raw_parts(devices, count) }.to_vec())
}

fn summary(device: *const OrtEpDevice) -> Result<EpDeviceSummary, OnnxRuntimeError> {
    let api = ort::api();
    // SAFETY: `device` came from GetEpDevices on the live environment, and EpDevice_EpName returns a NUL-terminated name the device owns.
    let ep_name = unsafe { CStr::from_ptr((api.EpDevice_EpName)(device)) }.to_string_lossy().into_owned();
    // SAFETY: ort-sys declares HardwareDevice_Type as returning `OrtHardwareDeviceType`, a `#[repr(i32)]` enum, so the declared and the transmuted pointer have the same size and the same "system" ABI and argument; reading the C enum as a plain `i32` makes a value outside the three declared variants an ordinary integer instead of an invalid enum.
    let hardware_device_type: RawHardwareDeviceType = unsafe { std::mem::transmute(api.HardwareDevice_Type) };
    // SAFETY: `device` came from GetEpDevices on the live environment, and EpDevice_Device returns the hardware device it owns.
    let raw = unsafe { hardware_device_type((api.EpDevice_Device)(device)) };
    Ok(EpDeviceSummary { ep_name, device_type: device_type_from_raw(raw)? })
}

fn c_string(text: &str) -> Result<CString, OnnxRuntimeError> {
    CString::new(text).map_err(|_| OnnxRuntimeError::NulInName(text.to_string()))
}

#[cfg(windows)]
fn ort_path(path: &Path) -> Result<Vec<u16>, OnnxRuntimeError> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(OnnxRuntimeError::NulInPath(path.to_path_buf()));
    }
    Ok(wide.into_iter().chain(Some(0)).collect())
}

#[cfg(unix)]
fn ort_path(path: &Path) -> Result<CString, OnnxRuntimeError> {
    use std::os::unix::ffi::OsStrExt;
    CString::new(path.as_os_str().as_bytes()).map_err(|_| OnnxRuntimeError::NulInPath(path.to_path_buf()))
}
