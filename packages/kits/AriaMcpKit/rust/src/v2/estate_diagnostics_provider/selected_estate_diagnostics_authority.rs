use crate::estate_registry::EstateRegistry;

/// Selected-v2's fixed authority. It intentionally has no route to registry
/// extras: only the default handle is admitted and revalidated.
pub struct SelectedEstateDiagnosticsAuthority<'a> {
    pub(super) registry: &'a EstateRegistry,
}
