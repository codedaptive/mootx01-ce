use ort::sys::OrtHardwareDeviceType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EpDeviceSummary {
    pub(crate) ep_name: String,
    pub(crate) device_type: OrtHardwareDeviceType,
}
