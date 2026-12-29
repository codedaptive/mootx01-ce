// intake/unclassified_sentinel.rs — the unclassified-content UDC sentinel.
/// The canonical unclassified-content sentinel UDC code ("000"). A frame carrying this code
/// at the `capture_with_mode` seam has not yet been classified; the seam
/// classifies via `eidetic_lib::lookup_no_record_with_kind` when content is non-empty. A frame
/// carrying any other code (e.g. explicit vault frontmatter `udc`) is
/// preserved as-is — the seam does not override explicit anchors.
pub(crate) const UNCLASSIFIED_SENTINEL: &str = "000";
