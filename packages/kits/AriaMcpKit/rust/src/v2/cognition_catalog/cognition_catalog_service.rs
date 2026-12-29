use std::collections::BTreeSet;

use uuid::Uuid;

/// A selected-surface view over direct lower registries.
pub struct CognitionCatalogService {
    pub(super) selected_estate_id: Uuid,
    pub(super) callable_tool_names: BTreeSet<String>,
}
