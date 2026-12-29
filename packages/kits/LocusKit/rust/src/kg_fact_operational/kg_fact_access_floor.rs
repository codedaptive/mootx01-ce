use super::*;

impl KGFact {
    /// Bit 17 — the fact's filed-access floor is recorded in bits 18-35
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor). A source
    /// re-grade never lowers an access field of a fact below its floor: each
    /// field becomes the stricter of the source's and the floor's. The floor
    /// is per field: a field holds the value this
    /// device filed the fact with where it filed it stricter than its source,
    /// and its laxest value otherwise (sensitivity normal 0, exportability
    /// public 32, trust raw 0; `fact_source_regrade::LAXEST_ACCESS`), which the
    /// merge passes through, so the fact follows its source both ways there:
    /// - a fact filed here holds its filed access until a re-grade first
    ///   writes it, so a clear bit 17 reads as the fields it holds stricter
    ///   than its source before that write, and the write records them
    ///   (`fact_source_regrade::write`);
    /// - a fact arriving from a peer has its floor recorded as the stricter of
    ///   the sender's floor and the fields it is filed stricter than its held
    ///   source (`normalized_arrival`);
    /// - an accepted fact a tightening demotes takes the access it held while
    ///   accepted on every field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor,
    ///   Demoted).
    /// A peer can add floor fields to a new row, never remove the ones this
    /// device's arrival rule sets, and never rewrite a held row's floor. Written
    /// to the row by direct updates; a demotion's event records the floor it
    /// sets through the write gate (`fact_source_regrade::access_floor_slot`,
    /// the only gate slot over these bits; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    /// Scope, Accepted facts). Every other writer of the
    /// operational bitmap preserves bits 17-36 (an identity refresh writes only
    /// `EXTRACTION_AXES_MASK`). The derivation receiver does not compare these
    /// bits (`RECEIVER_LOCAL_OPERATIONAL_BITS`).
    ///
    /// Wire value: 1 << 17 = 131072 (0x20000). Never reuse this position.
    pub const ACCESS_FLOOR_RECORDED_FLAG: i64 = 1 << 17;
    /// Where the floor's access fields sit in `operational_bitmap`: adjective
    /// bits 6-23 (sensitivity, exportability, trust) shifted left by this
    /// many, so bits 18-35.
    pub const ACCESS_FLOOR_SHIFT: i64 = 12;
    /// Bit 36 — the floor in bits 18-35 is final, treated per field and never
    /// re-derived: recorded per field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    /// Floor), or a stored whole floor
    /// conservatively marked by upgrade while `sourceDrawerID` is empty or
    /// names no drawer row, keeping the fields as stored. A live re-grade write that
    /// meets a stored whole floor also marks it, recording its fields through
    /// Never I-22 (`fact_source_regrade::without_i22`); a demotion can strengthen
    /// them to the accepted access. Every floor this build records sets it
    /// (`fact_source_regrade::recording_floor`).
    /// Bit 17 set with bit 36 clear is a floor recorded whole (written only
    /// by dev builds on 2026-10-07). On an active, pending or contested fact,
    /// the `mootx01 upgrade` lax repair re-derives it per field once and then
    /// marks it when a source is held; with no source held it only marks,
    /// keeping the fields as stored. Accepted and retired facts are outside
    /// that repair's scope (S-289). A floor carrying bit 36 is never re-derived,
    /// so a later upgrade cannot clear a field a source tightening has since met.
    ///
    /// Wire value: 1 << 36 = 68719476736. Never reuse this position.
    pub const ACCESS_FLOOR_PER_FIELD_FLAG: i64 = 1 << 36;
    /// Bits 17-36: the recorded flag, the floor's three access fields and the
    /// per-field mark.
    pub const ACCESS_FLOOR_MASK: i64 = Self::ACCESS_FLOOR_RECORDED_FLAG
        | (((1 << 24) - (1 << 6)) << Self::ACCESS_FLOOR_SHIFT)
        | Self::ACCESS_FLOOR_PER_FIELD_FLAG;

    /// The fact's recorded filed-access floor as adjective access fields (bits
    /// 6-23, every other bit clear), or `None` when none is recorded (bit 17
    /// clear), in which case the floor is read against the fact's source
    /// (`fact_source_regrade::floor`).
    pub fn access_floor(&self) -> Option<i64> {
        Self::access_floor_of(self.operational_bitmap)
    }

    /// The recorded filed-access floor an operational bitmap carries, as
    /// adjective access fields (bits 6-23), or `None` when bit 17 is clear.
    pub fn access_floor_of(operational: i64) -> Option<i64> {
        if operational & Self::ACCESS_FLOOR_RECORDED_FLAG == 0 {
            return None;
        }
        Some((operational >> Self::ACCESS_FLOOR_SHIFT) & ((1 << 24) - (1 << 6)))
    }
}
