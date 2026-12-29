use super::OTHER_IMPORTERS;
use crate::drawer_operational::CaptureChannel;

/// Operational capture-channel field (bits 0-5, `Drawer::capture_channel`).
const CAPTURE_CHANNEL_MASK: i64 = 0x3F;

/// Whether a drawer with this operational bitmap and actor was captured by
/// vault import: channel `ImportedFile` and an actor that is not one of
/// [`OTHER_IMPORTERS`] (`None`, an unknown actor, matches). The raw channel
/// bits are compared.
pub fn matches(operational_bitmap: i64, added_by: Option<&str>) -> bool {
    if operational_bitmap & CAPTURE_CHANNEL_MASK != CaptureChannel::ImportedFile.raw_value() {
        return false;
    }
    // `map_or`, not `is_none_or`: the crate's rust-version is 1.75.
    added_by.map_or(true, |actor| !OTHER_IMPORTERS.contains(&actor))
}
