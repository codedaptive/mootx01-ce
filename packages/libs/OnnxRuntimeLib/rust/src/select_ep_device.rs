use ort::sys::OrtHardwareDeviceType;

use crate::ep_device_summary::EpDeviceSummary;

pub(crate) fn select_ep_device(
    devices: &[EpDeviceSummary],
    ep_name: &str,
    device_type: OrtHardwareDeviceType,
) -> Option<usize> {
    devices.iter().position(|device| device.ep_name == ep_name && device.device_type == device_type)
}

#[cfg(test)]
#[path = "select_ep_device_tests.rs"]
mod tests;
