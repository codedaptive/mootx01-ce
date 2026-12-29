use crate::drawer::Drawer;

/// Prepared capture plus input-only predecessor and lineage intent.
/// Native stores resolve the named predecessor through transaction-owned rows
/// and return the drawer with its final lineage; none of this metadata adds
/// persisted fields to `Drawer`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct CaptureRequest {
    /// Fully prepared drawer, including all content, bitmap and clock fields.
    pub drawer: Drawer,
    /// Named predecessor, superseded before its active or contested lineage
    /// siblings when present; a pending sibling refuses the whole capture.
    pub prior_id: Option<String>,
    /// Caller-supplied lineage: must match a named predecessor when present.
    /// `None` inherits a named predecessor's lineage; without a predecessor,
    /// the prepared drawer's generated lineage is retained.
    pub lineage_id: Option<uuid::Uuid>,
    /// Internal fold-in intent: supersede with this actor and the capture call's
    /// `now`, including the genesis tick, instead of ordinary cascade metadata.
    pub(crate) fold_in_actor: Option<String>,
}
