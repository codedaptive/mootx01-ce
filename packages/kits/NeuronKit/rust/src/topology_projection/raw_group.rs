// topology_projection/raw_group.rs
//
// The `RawGroup` struct.

#[derive(Clone)]
pub(super) struct RawGroup {
    pub(super) raw_key: String,
    pub(super) members: Vec<String>,
}
