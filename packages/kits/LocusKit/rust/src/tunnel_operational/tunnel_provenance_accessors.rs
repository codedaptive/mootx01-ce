use crate::tunnel::Tunnel;

// Tunnel `provenance_bitmap` layout (recall-driven dreaming, low-to-high):
//   bit  0   is_dreamed   (1 bit) — set by dreaming pipeline when the
//            tunnel was proposed by REM-ALPHA or REM-THETA (emergent channel).
//            Cleared for declared tunnels (palace tunnels.json, vault wikilinks,
//            user-explicit `capture` tunnel frames). OMEGA retires only tunnels
//            where is_dreamed = 1 (§ 12.8 "provenance = dreamed AND not
//            reinforced by recall"). Declared tunnels (is_dreamed = 0) are
//            NEVER retired by OMEGA regardless of recall activity.
//   bits 1–63 reserved for future provenance axes.
impl Tunnel {
    // ─── Provenance accessors ───────────────

    /// Bit 0 of `provenance_bitmap` — dreamed-provenance flag.
    ///
    /// Set to 1 when this tunnel entered the substrate through the dreaming
    /// pipeline (REM-ALPHA or REM-THETA co-recall proposal, subsequently accepted).
    /// Set to 0 for all declared tunnels. OMEGA's retire predicate requires
    /// `is_dreamed == true` — declared tunnels are never retired (§ 12.8).
    pub const IS_DREAMED_BIT: i64 = 1 << 0;

    /// True when this tunnel has dreamed provenance (emerged from REM-ALPHA
    /// or REM-THETA co-recall). False for all declared tunnels.
    pub fn is_dreamed(&self) -> bool {
        self.provenance_bitmap & Self::IS_DREAMED_BIT != 0
    }

    /// Return a copy of this tunnel with `is_dreamed` stamped (bit 0 set).
    ///
    /// Used when the dreaming pipeline forms a real Tunnel from an accepted
    /// proposal. Declared tunnels never call this method.
    pub fn with_dreamed_provenance(&self) -> Tunnel {
        let mut copy = self.clone();
        copy.provenance_bitmap |= Self::IS_DREAMED_BIT;
        copy
    }
}
