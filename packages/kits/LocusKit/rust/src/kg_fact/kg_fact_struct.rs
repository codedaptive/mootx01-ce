/// A knowledge-graph fact extracted from drawer content.
///
/// Equality and hashing use the derived impls, so every field participates.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KGFact {
    /// Stable identifier. Callers replaying or importing already-
    /// extracted facts supply a deterministic id (typically derived
    /// from `source_drawer_id` + subject + predicate + object) so the
    /// kg_facts table can dedupe on re-extraction. Nothing in this module
    /// generates an id.
    pub id: String,

    /// Subject of the triple. Free-form string; the substrate does
    /// not enforce an entity vocabulary at this layer.
    pub subject: String,

    /// Predicate of the triple — the relationship vocabulary item
    /// linking subject and object. Free-form string at this rung.
    pub predicate: String,

    /// Object of the triple. Free-form string. May reference another
    /// entity by id or carry a literal value depending on the
    /// predicate; the value type makes no distinction.
    pub object: String,

    /// Identifier of the drawer this fact was extracted from — a
    /// **local** drawer id, or `""` when the fact is not anchored to a
    /// drawer. Nothing else is ever stored here: a host identity, a
    /// foreign palace's key, and a foreign record id each have their own
    /// field below. A non-empty value must resolve to a drawer in this
    /// estate; the capture verb fails the write when it does not.
    pub source_drawer_id: String,

    /// Identity of the agent or host binary that filed this fact — for
    /// example `"mootx01"` or `"aria-mcp-server"` when the fact arrives
    /// through the MCP surface. Free-form; `""` when the filer is not
    /// recorded. Provenance about *who wrote the row*, which is a
    /// different question from which drawer the fact was drawn from.
    pub added_by: String,

    /// The foreign palace's stable source key for the drawer this fact
    /// anchors to, carried verbatim from the exporting estate. Set only
    /// on palace-imported facts; `""` otherwise. The key is meaningful in
    /// the *foreign* estate's namespace and resolves to no local drawer,
    /// which is why it cannot live in `source_drawer_id`.
    ///
    /// The palace re-import dedup signature is built over this value, so it
    /// must survive round-trips byte-for-byte.
    pub foreign_source_key: String,

    /// The foreign palace's own identifier for the record that produced
    /// this fact — the triple id, e.g. `"t_fleet_works_with_skippy_0001"`.
    /// Set only on palace-imported facts; `""` otherwise. Like
    /// `foreign_source_key` this names a row in the foreign estate, not a
    /// local drawer.
    ///
    /// The importer signs the palace re-import dedup signature with this
    /// value when `foreign_source_key` is empty, so it too must round-trip
    /// verbatim.
    pub foreign_record_id: String,

    /// Verbatim evidence and its half-open source ranges. Negative offsets
    /// denote a legacy/manual fact without machine-resolved grounding.
    pub evidence_quote: String,
    pub evidence_start: i64,
    pub evidence_end: i64,
    pub evidence_start_utf8_byte: i64,
    pub evidence_end_utf8_byte: i64,

    /// Source and extractor provenance plus the rebuildable recall projection.
    pub source_digest: String,
    pub extractor_provider_id: String,
    pub extractor_model_id: String,
    pub extractor_model_version: String,
    pub extraction_schema_version: String,
    pub search_projection: String,
    pub search_projection_version: String,

    /// Adjective bitmap encoding state, trust, sensitivity, and
    /// exportability per spec § 5.5. Shares the encoding with
    /// `Drawer::adjective_bitmap`.
    pub adjective_bitmap: i64,

    /// Operational bitmap encoding extractor class, assertion kind,
    /// specificity, confidence band, and the canonical flag per spec
    /// § 5.6. See `kg_fact_operational.rs`.
    pub operational_bitmap: i64,

    /// Provenance bitmap carried from the source drawer at extraction
    /// time per `the packed provenance layout`.
    pub provenance_bitmap: i64,

    /// Templates that produced this fact (ADR-037, `kg_facts.template_bitmap`):
    /// bit n set means the template whose library definition carries
    /// `bit: n` produced it. A mask rather than an ID so one fact can record
    /// several templates. `0` records no template: manual, imported, legacy
    /// and non-template extractor facts. Bit 63 is never assigned. LocusKit
    /// stores and filters the mask; the template library owns the names.
    pub template_bitmap: i64,

    /// When this fact was filed. Epoch milliseconds — the granularity
    /// that survives SQLite TEXT ISO8601 storage (three fractional
    /// digits). The SQLite column is TEXT ISO8601 per the fleet rule.
    pub filed_at: i64,
}
