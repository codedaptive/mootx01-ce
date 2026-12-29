//! The classification of the manifest's `estate_uuid` value at open.
use super::*;

/// The classification of the manifest's `estate_uuid` value at open.
/// `Present` carries the parsed UUID (for stamping) plus the raw stored
/// text (the key of the estate clock, whose node id hashes it; the bytes match
/// the Swift port's).
/// `Absent` means no text value is stored under the key (no row, or a non-text
/// value): a fresh estate. A present-but-malformed
/// value is NOT a variant here — it surfaces as `Err(CorruptStoredValue)`
/// from `classify_estate_uuid`, because conflating corruption with a fresh
/// estate would mask data loss.
#[derive(Debug)]
pub(super) enum EstateUuidState {
    Present { uuid: Uuid, raw_text: String },
    Absent,
}
