// The raw-value strings the engine reads and writes: `EstateKind`, `SyncMode` and
// `EstateMountState` raw values, and the wire form of an estate handle's UUID. Shared by
// the verbs, the read reflection and the test seams.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateKind, EstateMountState, SyncMode};

/// Render an `EstateMountState` as its wire raw-value string ("mounted" | "quiesced" | "draining"). The
/// transitional `Unmounted` state never reaches a read payload (the estate is
/// dropped from the registry on close), but is mapped for completeness.
pub(super) fn mount_state_raw(state: EstateMountState) -> &'static str {
    match state {
        EstateMountState::Mounted => "mounted",
        EstateMountState::Quiesced => "quiesced",
        EstateMountState::Draining => "draining",
        EstateMountState::Unmounted => "unmounted",
    }
}

/// Parse the `EstateKind` raw value, or `None` for an unknown value.
pub(super) fn parse_kind(s: &str) -> Option<EstateKind> {
    match s {
        "GLK" => Some(EstateKind::Glk),
        "CorpusOnly" => Some(EstateKind::CorpusOnly),
        "LocusOnly" => Some(EstateKind::LocusOnly),
        _ => None,
    }
}

/// The `EstateKind` raw value for a kind. The coordinator's `raw_value` is not
/// re-exported as a method here, so the host renders it locally to keep the badge
/// string stable.
pub(super) fn kind_raw(kind: EstateKind) -> &'static str {
    match kind {
        EstateKind::Glk => "GLK",
        EstateKind::CorpusOnly => "CorpusOnly",
        EstateKind::LocusOnly => "LocusOnly",
    }
}

/// Parse the `SyncMode` raw value, or `None` for an unknown value.
pub(super) fn parse_sync_mode(s: &str) -> Option<SyncMode> {
    match s {
        "None" => Some(SyncMode::None),
        "CloudKit" => Some(SyncMode::CloudKit),
        "Federation" => Some(SyncMode::Federation),
        _ => None,
    }
}

/// Render an `EstateHandle`'s UUID as the uppercase hyphenated string used as the
/// provenance map key and the wire `estateUUID` in both ports.
pub(super) fn uuid_string(handle: &EstateHandle) -> String {
    format!("{:X}", uuid::Uuid::from_bytes(handle.estate_uuid))
}
