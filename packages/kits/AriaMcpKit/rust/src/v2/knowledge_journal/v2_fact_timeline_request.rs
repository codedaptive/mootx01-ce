//! `V2FactTimelineRequest`: the `moot_fact_timeline` arguments.

use locus_kit::fact_query::FactQuery;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2FactTimelineRequest { pub canonical_query: Option<FactQuery>, pub subject: String, pub predicate: Option<String>, pub limit: usize, pub estate_id: Option<Uuid> }
