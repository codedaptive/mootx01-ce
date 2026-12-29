use uuid::Uuid;

/// A unit of verbatim content stored in the MemPalace surface.
///
/// The three Int64 bitmaps (`provenance`, `adjective_bitmap`,
/// `operational_bitmap`) carry the typed-axis state defined in `provenance.rs`,
/// `adjectives.rs`, and the `drawer_operational` module respectively. Accessors for the
/// provenance axes live in `drawer/drawer_provenance.rs`; accessors for the
/// operational axes live in the `drawer_operational` module.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Drawer {
    /// Stable identifier supplied by the caller. Content that is already known
    /// should be given a deterministic id.
    pub id: String,

    /// Lineage identifier shared across all versions of a single
    /// content lineage per spec § 5.10. Always present, never None.
    /// `Drawer::new` assigns a fresh UUID, so each new drawer is its own lineage
    /// by default.
    pub lineage_id: Uuid,

    /// The content as filed. Verbatim, no transformation.
    pub content: String,

    /// UUID of the room node that contains this drawer.
    /// Foreign key to nodes.id; the referenced node has depth=2
    /// (room level) in the estate containment tree.
    pub parent_node_id: String,

    /// Optional path of the file this drawer was ingested from.
    pub source_file: Option<String>,

    /// Optional position of this drawer inside its source. Used by the
    /// directory walker to dedup re-ingest cycles.
    pub chunk_index: Option<i64>,

    /// Name of the agent or process that filed this drawer.
    pub added_by: String,

    /// When the drawer was added. Epoch milliseconds; the SQLite column stores
    /// ISO8601 TEXT per the fleet rule.
    pub filed_at: i64,

    /// When the content happened or was authored in the world. For streaming
    /// capture this equals `filed_at`. For bulk historical ingestion callers supply
    /// the original authorship date. The fingerprint's capture-week bucket keys off
    /// this field, not `filed_at` (two-clock ingest). Epoch milliseconds. Always
    /// non-optional: resolved eagerly to `filed_at` at construction, so the struct never
    /// carries an absent value. Stored as TEXT ISO8601 at the SQLite boundary per the
    /// fleet date-storage rule. The SQLite column is NOT NULL since v23: the v22 → v23
    /// hop repairs any NULL to `filedAt` first, and decoding a NULL row fails rather
    /// than substituting a value.
    pub event_time: i64,

    /// Identifier of the embedding model that produced (or will
    /// produce) the vector for this drawer.
    pub embedding_model_id: String,

    /// When this drawer was tombstoned, if it has been. Written by
    /// expunge/tombstone paths; `None` while the drawer is active.
    pub tombstoned_at: Option<i64>,

    /// Batch identifier used for receipt-based rollback of a tombstone.
    /// Reserved for the soft-delete workflow.
    pub removed_by_batch: Option<String>,

    /// Provenance bitmap encoding source type, channel, provenance capture
    /// channel, confirmation, confidence, sensitivity, and enrichment
    /// status per the packed provenance layout. See `provenance.rs`
    /// for the axis enums and the accessor methods in
    /// `drawer/drawer_provenance.rs` for type-safe decoding.
    pub provenance: i64,

    /// Adjective bitmap encoding state, sensitivity, exportability, and
    /// trust per spec § 5.5. See `adjectives.rs` for the four axis enums.
    pub adjective_bitmap: i64,

    /// Operational bitmap encoding capture channel, content kind,
    /// feature flags, the lineage-clustering bit, and the
    /// state-extension flag per spec § 5.6. See the `drawer_operational`
    /// module for the enums, the feature-flag bitset constants, and the
    /// accessor methods.
    pub operational_bitmap: i64,

    /// UDC (Universal Decimal Classification) code locating this
    /// drawer in the depth axis of the universal lattice per spec § 5.8
    /// and I-5. Empty string means "no anchor declared" — the no-anchor
    /// sentinel is empty rather than None so the SQLite column can be
    /// `NOT NULL DEFAULT ''`.
    pub udc_code: String,

    /// Optional UDC facet expression refining `udc_code`. None means
    /// "no facet expression" — distinguishes "no facets recorded" from
    /// "facet expression intentionally blank."
    pub udc_facets: Option<String>,

    /// Primary Wikidata Q-ID anchoring this drawer to a stable concept
    /// identifier (e.g., `Q11351` for "organic chemistry").
    pub wikidata_qid: Option<String>,

    /// Comma-separated secondary Wikidata Q-IDs for drawers whose
    /// content spans multiple concepts. Stored as a single TEXT column
    /// rather than a join table because the lattice anchor is read in
    /// every retrieval path. Format is the comma-separated Q-ID list
    /// with no internal whitespace.
    pub wikidata_qids_secondary: Option<String>,

    /// The SSC facts of this drawer's content (Encoder Rerank Program §6):
    /// the grammar-v1 fact anchors as inner text without the `(*[` `]*)`
    /// delimiters, pairs comma-separated, e.g. `kind: hobby, entity:
    /// painting, place: brazil`. None when the content has no fact anchors
    /// and None after every content write (the same statement that bumps
    /// `content_hash` clears it), which is the enrichment stage's "needs
    /// facts" predicate. Written by `DrawerStore::set_ssc_facts`; the BM25
    /// document takes its tokens and the candidate row renders it. Rides the
    /// structured hydration tier.
    pub ssc_facts: Option<String>,

    /// The one-sentence AI-FACING subject line for this drawer's content
    /// (progressive recall): telegraphic register, entities and
    /// claims front-loaded, length-contracted (SUBJECT_LENGTH_CONTRACT
    /// chars) at every producer boundary. RETURNED on recall rows so a
    /// consuming AI can judge pursue-or-skip without reading the body;
    /// NEVER indexed or searched, because ranking is content-only by design.
    /// None means "no subject yet" and is the backfill-eligibility
    /// predicate — no staleness flag, no bool; callers test
    /// `subject.is_some()`. The three `subject*` fields are None together
    /// or populated together (one atomic write,
    /// `set_subject_representation`); every write that touches `content`
    /// NULLs all three in the same statement.
    pub subject: Option<String>,

    /// Identifier of the producer contract that wrote `subject`, carrying
    /// the provenance tier ("ai-v1" filing/backfill AI; "minillm-v1"
    /// model rider). A row whose value differs from the estate's current
    /// best contract is a regeneration candidate. None iff `subject` is
    /// None.
    pub subject_pipeline_version: Option<String>,

    /// When the subject was generated (epoch millis, stored as TEXT
    /// ISO8601 by the timestamp column type). Audit and sweep
    /// observability only. None iff `subject` is None.
    pub subject_at: Option<i64>,

}
