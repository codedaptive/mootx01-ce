//! `V2KnowledgeFact`: one source-faithful public fact row.

use uuid::Uuid;

/// Source-faithful public rows. `None` is deliberate: KG facts may be
/// unanchored and tunnels may be room-level.  Render wiring must preserve it
/// rather than fabricate a UUID merely to satisfy a narrower row schema.
// `PartialEq` without `Eq`: the canonical value's template payload carries `f64` confidences.
#[derive(Debug,Clone,PartialEq)] pub struct V2KnowledgeFact {
    pub canonical_value:Option<locus_kit::fact_query::KGFactCanonicalValue>,
    pub fact_id:Uuid,
    pub subject:String,
    pub predicate:String,
    pub object:String,
    pub source_memory_id:Option<Uuid>,
    pub event_time_millis:i64,
    /// Lowercase state name (`active`, `withdrawn`, ...).
    pub state:String,
    /// The visible source drawer's read-time context. All four are `None`
    /// exactly when the fact has no source (unanchored); a fact whose source
    /// is missing or hidden is not returned at all.
    pub source_state:Option<String>,
    pub source_filed_at_millis:Option<i64>,
    pub source_event_time_millis:Option<i64>,
    /// Visible successors of a superseded source, in UUID order; empty for a
    /// source that is not superseded or whose successors are all hidden.
    pub source_superseded_by:Option<Vec<Uuid>>,
    /// The stored evidence quote; `None` when it is empty.
    pub evidence_quote:Option<String>,
    /// The fact's review state (contract 2.0.0 C17), from `KGFact::is_provisional`.
    /// A wire projection field, not stored state: the fact keeps it as a bitmap bit.
    pub provisional:bool,
}
