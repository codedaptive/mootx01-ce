// MARK: - DrawerFeatureFlags

/// Feature-flag bitset constants. Lives in bits 12–23 of
/// `Drawer::operational_bitmap` (12-bit bitset: 10 named single bits at
/// 12..21, then the 2-bit `vague_level` field at 22..23). Per cookbook §2.4.
///
/// Bit positions are fixed wire values, shared byte-for-byte with the Swift port.
pub struct DrawerFeatureFlags;
