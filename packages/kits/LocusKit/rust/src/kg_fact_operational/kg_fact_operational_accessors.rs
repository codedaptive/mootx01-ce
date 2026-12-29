use super::*;

impl KGFact {
    /// Bit 14 — the fact's two span-store vectors (subject half at
    /// `vector_index` 0, body half at 1) exist in SynapseKit's `vectors`
    /// table under the ACTIVE encoder model.
    ///
    /// The fact twin of drawer bit 27 (`DrawerFeatureFlags::SPAN_INDEXED`).
    /// Set by `DrawerStore::set_fact_vectors_indexed` after the two rows are
    /// written (the fact-filing verb inline, or the span-encode duty's fact
    /// batch). Cleared on every active fact by `EncoderModelStore::activate`,
    /// so the duty re-encodes under the new model. Never set on insert: the
    /// store masks it off every inserted row, because a row that has just
    /// been written has no vectors yet.
    ///
    /// On a RETIRED fact the bit means "span vectors may still exist and must
    /// be deleted": every retire in the drawer store (`withdraw_kg_fact`, the
    /// extraction publication's replacement retire) sets it on the retired
    /// row, and the fact withdrawal verb or the span-encode duty's sweep
    /// clears it once the rows are deleted under every encoder lane.
    ///
    /// Two debt predicates read it: an ACTIVE fact with the bit clear owes
    /// its vectors (`fact_vector_debt_batch`); a RETIRED fact with the bit
    /// set still has rows to delete (`retired_fact_vector_holders`).
    ///
    /// Like drawer bits 26/27 this is a derived-signal bit written by a
    /// direct bitmap update, not through the audit gate. It sits inside the
    /// write-gate vocabulary's `feature_flags` bitset slot (operational bits
    /// 12–23, no enumerated values), so a later gated write on the fact — the
    /// withdrawal's retract — admits a prior bitmap that carries it.
    ///
    /// Wire value: 1 << 14 = 16384 (0x4000). Never reuse this position.
    pub const FACT_VECTORS_INDEXED_FLAG: i64 = 1 << 14;

    /// Decode bit 14 of `operational_bitmap`: true when the fact's two span
    /// vectors are stored under the active encoder model.
    pub fn is_fact_vectors_indexed(&self) -> bool {
        self.operational_bitmap & Self::FACT_VECTORS_INDEXED_FLAG != 0
    }

    /// Decode bits 0–3 of `operational_bitmap` as a `KGExtractorClass`.
    pub fn extractor_class(&self) -> KGExtractorClass {
        KGExtractorClass::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 4))
    }

    /// Decode bits 4–6 of `operational_bitmap` as a `KGAssertionKind`.
    pub fn assertion_kind(&self) -> KGAssertionKind {
        KGAssertionKind::from_raw(bit_field::extract_field(self.operational_bitmap, 4, 3))
    }

    /// Decode bits 7–9 of `operational_bitmap` as a `KGSpecificity`.
    /// Returns `General` for the intentionally-gapped scale raws (1,
    /// 3, 5, 7).
    pub fn specificity(&self) -> KGSpecificity {
        KGSpecificity::from_raw(bit_field::extract_field(self.operational_bitmap, 7, 3))
    }

    /// Decode bits 10–12 of `operational_bitmap` as a
    /// `KGConfidenceBand`. Returns `Unknown` for the intentionally-
    /// gapped scale raws (3, 5, 7).
    pub fn confidence_band(&self) -> KGConfidenceBand {
        KGConfidenceBand::from_raw(bit_field::extract_field(self.operational_bitmap, 10, 3))
    }

    /// Decode bit 13 of `operational_bitmap`. True when this fact has
    /// been promoted to canonical-to-estate status (a fact every
    /// agent in the estate should treat as load-bearing); false when
    /// it is local to its source drawer.
    pub fn is_canonical(&self) -> bool {
        bit_field::extract_flag(self.operational_bitmap, 13)
    }

    /// The bit position of `is_provisional` in `operational_bitmap`.
    pub const PROVISIONAL_BIT: u32 = 15;
    /// `is_provisional` as a mask over `operational_bitmap`.
    pub const PROVISIONAL_MASK: i64 = 1 << 15;
    /// The fact review bits of `operational_bitmap`: today bit 15
    /// (`is_provisional`) alone. The accept audit entry records only these
    /// bits, so a derived signal such as bit 14 (`fact_vectors_indexed`) or an
    /// extraction axis never enters a review record.
    pub const REVIEW_BITS_MASK: i64 = Self::PROVISIONAL_MASK;
    /// Bit 16: the cloud Jev judge decided this fact. Its confidence is Jev's
    /// p(true), which passed its template group's cut. Clear means the on-device
    /// judge decided it, or no judge did; every fact stored before the bit
    /// existed reads clear. Written by the fact duty (`fact_operational_bitmap`)
    /// and rewritten by an identity refresh with the other extraction axes.
    /// Inside the write-gate vocabulary's `feature_flags` bitset slot (operational
    /// bits 12-23). Travels with the fact on sync. Wire value 1 << 16 = 65536;
    /// never reuse this position.
    pub const JUDGED_BY_JEV_BIT: u32 = 16;
    /// `is_judged_by_jev` as a mask over `operational_bitmap`.
    pub const JUDGED_BY_JEV_MASK: i64 = 1 << 16;

    /// Decode bit 16 of `operational_bitmap`: true when the Jev judge decided
    /// the fact.
    pub fn is_judged_by_jev(&self) -> bool {
        self.operational_bitmap & Self::JUDGED_BY_JEV_MASK != 0
    }

    /// The extraction axes of `operational_bitmap`: bits 0-12 (extractor
    /// class, assertion kind, specificity and confidence band) and bit 16
    /// (which judge decided it), the bits the fact duty writes for each pass.
    /// An identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh)
    /// rewrites exactly these; bit 13 (canonical), bit 14 (span vectors, which
    /// encode subject, predicate and object, none of which a refresh changes),
    /// bit 15 (review state) and bits 17-62 keep their stored values.
    pub const EXTRACTION_AXES_MASK: i64 = ((1 << 13) - 1) | Self::JUDGED_BY_JEV_MASK;
}
