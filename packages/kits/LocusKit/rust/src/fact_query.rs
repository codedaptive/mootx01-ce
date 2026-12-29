//! Structured enumeration of canonical facts. No semantic question is sent to
//! dense retrieval; callers name predicates/shapes and receive source history.
use crate::{estate::Estate, kg_fact::KGFact, drawer::Drawer};
use crate::declared_state_raws;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod kg_fact_template_payload;
mod kg_fact_canonical_value;
mod swift_serde;
mod fact_source_state;
mod fact_source_scope;
mod kg_fact_review_state;
mod kg_fact_review_state_inherent;
mod fact_query_struct;
mod fact_source_context;
mod fact_query_record;
mod fact_coverage;
mod fact_coverage_inherent;
mod fact_query_page;
mod fact_coverage_resolver;
mod cursor;
mod encode_cursor;
mod decode_cursor;
mod estate_canonical_fact_values;
mod estate_query_facts;
mod digest;
mod valid_saved_attribution;
mod saved_grounding_tokens;

pub use kg_fact_template_payload::KGFactTemplatePayload;
pub use kg_fact_canonical_value::KGFactCanonicalValue;
pub(crate) use swift_serde::swift_int;
use swift_serde::{swift_modality, swift_optional_int, swift_polarity, swift_proof, swift_temporal_precision, swift_value_type};
pub use fact_source_state::FactSourceState;
pub use fact_source_scope::FactSourceScope;
pub use kg_fact_review_state::KGFactReviewState;
pub use fact_query_struct::FactQuery;
pub use fact_source_context::FactSourceContext;
pub use fact_query_record::FactQueryRecord;
pub use fact_coverage::FactCoverage;
pub use fact_query_page::FactQueryPage;
pub use fact_coverage_resolver::FactCoverageResolver;
use cursor::Cursor;
use encode_cursor::encode_cursor;
use decode_cursor::decode_cursor;
use digest::{hash, recordsafe_digest};
use valid_saved_attribution::valid_saved_attribution;
use saved_grounding_tokens::saved_grounding_tokens;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod saved_grounding_token_tests;

#[cfg(test)]
mod spaced_saved_attribution_tests;
