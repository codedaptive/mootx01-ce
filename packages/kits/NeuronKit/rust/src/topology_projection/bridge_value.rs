// topology_projection/bridge_value.rs
//
// The `BridgeValue` struct.

#[derive(Default, Clone)]
pub(super) struct BridgeValue {
    pub(super) weight: f64,
    pub(super) count: usize,
    pub(super) source_representative: Option<(String, f64)>,
    pub(super) target_representative: Option<(String, f64)>,
}
