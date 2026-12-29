use crate::ModelComputeUnit;

pub(super) struct InFlight {
    pub(super) package_id: Option<String>,
    pub(super) unit: Option<ModelComputeUnit>,
    pub(super) with_model: bool,
    pub(super) answers_work: bool,
    pub(super) serial: u64,
    pub(super) abandoned: bool,
    #[cfg(test)]
    pub(super) watchdog: Option<std::time::Duration>,
}
