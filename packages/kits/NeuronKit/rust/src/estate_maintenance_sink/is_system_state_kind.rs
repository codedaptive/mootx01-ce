// estate_maintenance_sink/is_system_state_kind.rs
//
// The `is_system_state_kind` function.

/// Whether a maintenance-cycle proposal `kind` label targets the estate's own
/// state rather than a drawer: by-reference drift (`byReferenceDrift`) and
/// audit integrity (any `other:` label). Those go through GLK
/// `propose_system_state`; every other kind goes through GLK `propose`.
pub(super) fn is_system_state_kind(kind: &str) -> bool {
    kind == "byReferenceDrift" || kind.starts_with("other:")
}
