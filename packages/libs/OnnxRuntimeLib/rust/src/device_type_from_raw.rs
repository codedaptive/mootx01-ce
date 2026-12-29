use ort::sys::OrtHardwareDeviceType;

use crate::OnnxRuntimeError;

pub(crate) fn device_type_from_raw(raw: i32) -> Result<OrtHardwareDeviceType, OnnxRuntimeError> {
    match raw {
        0 => Ok(OrtHardwareDeviceType::OrtHardwareDeviceType_CPU),
        1 => Ok(OrtHardwareDeviceType::OrtHardwareDeviceType_GPU),
        2 => Ok(OrtHardwareDeviceType::OrtHardwareDeviceType_NPU),
        _ => Err(OnnxRuntimeError::UnknownHardwareDeviceType(raw)),
    }
}

#[cfg(test)]
#[path = "device_type_from_raw_tests.rs"]
mod tests;
