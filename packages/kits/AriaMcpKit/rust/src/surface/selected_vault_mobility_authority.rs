/// The selected v2 vault slice admits only the default estate and retains the
/// caller binding through the direct lower call and its readback.
pub(super) struct SelectedVaultMobilityAuthority<'a> {
    pub(super) registry: &'a crate::estate_registry::EstateRegistry,
    pub(super) now_millis: i64,
}
