use crate::drawer::Drawer;
use substrate_kernel::bit_field;

// MARK: - Adjective accessors (cookbook §2.3)

impl Drawer {
    /// True when this row's graph contribution is owed a recalc.
    /// Cookbook §2.3 bit 26.
    ///
    /// Polarity is *obligation*, not state: true = recalc owed,
    /// false = no recalc owed. Expunge sets bit 26 on the target row and on
    /// the lineage siblings it admits (`expunge_gated`); other writes persist
    /// the bitmap they are handed (row serialization, inbound sync of a
    /// peer's expunged row). Known divergence (BUG K-628): expunge is the only
    /// LocusKit writer that sets bit 26; a bitmap handed to a capture, or a
    /// drawer row received from a peer through the inbound seam, keeps the
    /// bit 26 it carries; no code path clears it.
    /// The design this bit is for: the dreaming pass clears it after it
    /// has reconciled the affected neighborhood (cookbook §9.5.1), so a
    /// set bit marks the dreaming recalc queue.
    pub fn dreaming_recalc_required(&self) -> bool {
        // Cookbook §2.3 bit 26.
        bit_field::extract_flag(self.adjective_bitmap, 26)
    }

    /// True when a valid integrity seal exists for this row's current
    /// state. Cookbook §2.3 bit 27.
    ///
    /// Polarity: 1 = sealed (higher custody trust), 0 = unsealed (more
    /// recent / emergent). Cached *trust hint* only — the proof is the
    /// seal stored elsewhere; if bit and seal disagree, the seal wins.
    /// Known divergence (BUG K-571): no LocusKit writer sets bit 27; a drawer
    /// row received from a peer through the inbound seam keeps the bit 27 it
    /// carries. The design this bit is for: strict stamps 1 at write; lazy
    /// stamps 0 at write and the dreaming pass flips to 1, so unsealed rows
    /// would be the dreaming seal queue (`!sealed()`).
    pub fn sealed(&self) -> bool {
        // Cookbook §2.3 bit 27.
        bit_field::extract_flag(self.adjective_bitmap, 27)
    }
}
