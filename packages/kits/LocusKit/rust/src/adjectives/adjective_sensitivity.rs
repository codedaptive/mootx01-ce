/// Sensitivity axis on the adjective bitmap — per-row access posture.
/// Lives in bits 6–11 of `Drawer.adjective_bitmap` (6 bits, 64 values).
/// Per cookbook §2.3 / §2.8.
///
/// Distinct from `Sensitivity` on the provenance bitmap (which is a
/// 2-bit contiguous encoding at bits 16–17 of the provenance column).
/// The adjective sensitivity uses a scale-gapped encoding: cases sit
/// at raw values 0/16/32/48 (cookbook §2.3) to leave generous room
/// for intermediate tiers without disturbing equality or ordering
/// masks.
///
/// The qualified type name (`AdjectiveSensitivity` rather than
/// `Sensitivity`) keeps both sensitivity surfaces visible on `Drawer`
/// without a type-name collision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum AdjectiveSensitivity {
    /// Raw value 0 — default access posture.
    Normal = 0,
    /// Raw value 16 — cookbook §2.3 scale-gapped.
    Elevated = 16,
    /// Raw value 32 — cookbook §2.3 scale-gapped.
    Restricted = 32,
    /// Raw value 48 — cookbook §2.3 scale-gapped; maximum adjective sensitivity.
    Secret = 48,
}
