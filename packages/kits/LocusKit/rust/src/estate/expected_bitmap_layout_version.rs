// MARK: - Bitmap layout compatibility

/// The bitmap layout version this kit speaks. `Estate::open` refuses
/// to open a backing store whose manifest carries a different value,
/// returning `EstateError::ManifestMismatch { key:
/// "bitmap_layout_version", ... }`. Bumped lock-step with any
/// breaking change to a bitmap layout, see spec §13.2.
pub const EXPECTED_BITMAP_LAYOUT_VERSION: &str = "v1.0";
