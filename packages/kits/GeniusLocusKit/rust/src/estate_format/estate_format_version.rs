// estate_format_version.rs: the estate-format version and its named formats.

/// Serialised as `{"major": 1, "minor": 8}`: the shape the estate manifest
/// (`estate.json`) records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct EstateFormatVersion {
    pub major: u32,
    pub minor: u32,
}

impl EstateFormatVersion {
    pub const V1_0: Self = Self { major: 1, minor: 0 };
    pub const V1_1: Self = Self { major: 1, minor: 1 };
    /// Format 1.2: the corpus_index_state composition_policy column, added at open
    /// by CorpusKit's own checkpoint ladder; no migration capsule separates 1.1 from 1.2.
    pub const V1_2: Self = Self { major: 1, minor: 2 };
    /// Format 1.3: the drawers distilled_source_digest column (LocusKit schema
    /// v18) reaches populated estates through the migration catalog.
    pub const V1_3: Self = Self { major: 1, minor: 3 };
    /// Format 1.4: the retired index composition policy setting (LocusKit manifest key
    /// `index_composition_policy`); no migration capsule separates 1.3 from 1.4.
    pub const V1_4: Self = Self { major: 1, minor: 4 };
    /// Format 1.5: the schema-version ledger carries the vector tier under
    /// its SynapseKit ids (`SynapseKit`, `SynapseKitClaims`); the rows of
    /// every populated estate are moved there through the migration catalog.
    pub const V1_5: Self = Self { major: 1, minor: 5 };
    /// Format 1.6: the retired `corpus_index_state.composition_policy` column
    /// is dropped from every populated estate through the migration catalog
    /// (CorpusKit checkpoint schema v4).
    pub const V1_6: Self = Self { major: 1, minor: 6 };
    /// Format 1.7: the whole-record float rows (`vectors` kind 1) and the
    /// `hnsw_graph` rows are vacuumed from every populated estate through the
    /// migration catalog, the binary sidecar is rebuilt and the float
    /// representation claim is released; a fresh estate is born without them.
    pub const V1_7: Self = Self { major: 1, minor: 7 };
    /// Format 1.8: the fact-extraction toggle (the `fact_extraction` setting, a
    /// preferences-table row) is seeded as `"on"` on every populated estate
    /// through the migration catalog, so the on-by-default ruling is recorded
    /// per estate rather than inferred from an absent row, and an operator's
    /// opt-out survives a later change to the default.
    pub const V1_8: Self = Self { major: 1, minor: 8 };
    /// Format 1.9: the consolidation, contradiction_sweep,
    /// cross_encoder_routing, maintenance and adaptive_recall preferences are
    /// seeded "on" on every populated estate, and the recall_ratings table
    /// exists.
    pub const V1_9: Self = Self { major: 1, minor: 9 };
    pub const V1_10: Self = Self { major: 1, minor: 10 };
    pub const V1_11: Self = Self { major: 1, minor: 11 };
    pub const V1_12: Self = Self { major: 1, minor: 12 };
    pub const V1_13: Self = Self { major: 1, minor: 13 };
    pub const V1_14: Self = Self { major: 1, minor: 14 };
    /// Format 1.15: LocusKit schema v22, `kg_facts.template_bitmap` (ADR-037).
    pub const V1_15: Self = Self { major: 1, minor: 15 };
    /// Format 1.16: GeniusLocusKitDerivations schema v2,
    /// `derivation_results.quality_rank` (this device's acceptance rank per result).
    pub const V1_16: Self = Self { major: 1, minor: 16 };
    /// Format 1.17: the grants table's `scope_json` and `lifetime_json` hold
    /// the type-tagged wire form with an ISO-8601 millisecond `until` deadline
    /// in both ports; no schema change.
    pub const V1_17: Self = Self { major: 1, minor: 17 };
    /// Format 1.18: every CorpusKit tombstone in `corpus_index_state` written
    /// before CorpusKit recorded bit 16 (`shared_rows_retained`) carries it, so
    /// CorpusKit's release sweep deletes the shared-family vector rows such a
    /// removal kept; no schema change.
    pub const V1_18: Self = Self { major: 1, minor: 18 };
    /// Format 1.19: an estate stamped 1.19 declares its at-rest posture only by
    /// an owner's choice. A stamp below 1.19 may carry a plaintext declaration
    /// that an earlier build wrote for a database file that did not exist yet.
    /// GeniusLocusKit reads no posture from the stamp; the 1.18 → 1.19 hop writes
    /// the stamp and nothing else; no schema change.
    pub const V1_19: Self = Self { major: 1, minor: 19 };
    pub const CURRENT: Self = Self::V1_19;
}

impl std::fmt::Display for EstateFormatVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}
