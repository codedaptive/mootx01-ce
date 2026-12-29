/// The entire public write contract: one required boolean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct V2MonitoringSetRequest {
    pub enabled: bool,
}
