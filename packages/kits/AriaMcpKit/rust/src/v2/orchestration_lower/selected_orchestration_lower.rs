use crate::estate_registry::EstateRegistry;

/// Adapter over the registry's selected default estate.  It admits no direct
/// route to an additional estate: federation is the only cross-estate read.
pub struct SelectedOrchestrationLower<'a> {
    pub(super) registry: &'a EstateRegistry,
}
