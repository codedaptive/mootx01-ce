#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct TopologyWindowState {
    pub(super) signature: Option<String>,
    pub(super) read_secs: Option<f64>,
}
