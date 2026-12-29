use crate::ep_device_summary::EpDeviceSummary;

pub(crate) struct RecordingPluginRuntime {
    pub(crate) devices: Vec<EpDeviceSummary>,
    pub(crate) register_error: Option<&'static str>,
    pub(crate) log: Vec<String>,
}
