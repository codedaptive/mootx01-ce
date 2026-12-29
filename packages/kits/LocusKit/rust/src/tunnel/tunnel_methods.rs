use super::Tunnel;
use crate::adjectives::AdjectiveSensitivity;
use crate::tunnel_operational::TunnelKind;
use substrate_kernel::bit_field;

impl Tunnel {
    /// Construct a tunnel with all-zero bitmaps and the default
    /// `TunnelKind::References`. Callers wanting non-default
    /// bitmaps or a different kind populate the struct fields directly
    /// because Rust does not have argument defaults. The eight
    /// required arguments map one-to-one onto the fields, so the too-many-arguments
    /// lint is allowed rather than the constructor reshaped.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        source_wing: String,
        source_room: String,
        target_wing: String,
        target_room: String,
        label: String,
        added_by: String,
        filed_at: i64,
    ) -> Self {
        Tunnel {
            id,
            source_wing,
            source_room,
            source_drawer_id: None,
            target_wing,
            target_room,
            target_drawer_id: None,
            label,
            kind: TunnelKind::References,
            adjective_bitmap: 0,
            operational_bitmap: 0,
            provenance_bitmap: 0,
            added_by,
            filed_at,
            tombstoned_at: None,
            removed_by_batch: None,
            order_key: None,
            ext: None,
        }
    }

    /// Decode bits 6–11 of `adjective_bitmap` as an `AdjectiveSensitivity`.
    ///
    /// Returns `AdjectiveSensitivity::Secret` for undeclared raw values (fail
    /// closed to the most restricted tier), the same decode as
    /// `KGFact::adjective_sensitivity` and `Drawer::adjective_sensitivity`.
    /// Named `adjective_sensitivity` (not `sensitivity`) to avoid colliding
    /// with the provenance-bitmap sensitivity accessor. Cookbook §2.3 6-bit
    /// field.
    pub fn adjective_sensitivity(&self) -> AdjectiveSensitivity {
        // Cookbook §2.3: sensitivity at bits 6–11 of adjective_bitmap.
        AdjectiveSensitivity::from_raw(bit_field::extract_field(self.adjective_bitmap, 6, 6))
    }
}
