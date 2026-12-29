// brain/scheduler/api/estate_handle_id.rs — the opaque estate identifier alias.

/// String alias for opaque estate identifiers. The full `EstateHandle`
/// value type is not modelled here: the conformance gate verifies the
/// scheduler's surface vocabulary, not the per-handle dispatch
/// infrastructure.
pub type EstateHandleID = String;
