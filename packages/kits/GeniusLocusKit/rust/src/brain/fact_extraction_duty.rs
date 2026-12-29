//! Source-grounded KGFact extraction duty.

mod candidate_semantic_key;
mod distilled_fact_id;
mod estate_coordinator_activate_fact_extractor;
mod estate_coordinator_fact_extractor_registration;
mod estate_coordinator_run_fact_extraction_batch;
mod extraction_metadata;
mod fact_extraction_batch_result;
mod fact_operational_bitmap;
mod source_digest;

pub(super) use candidate_semantic_key::candidate_semantic_key;
pub(super) use distilled_fact_id::distilled_fact_id;
pub(super) use extraction_metadata::extraction_metadata;
pub use fact_extraction_batch_result::FactExtractionBatchResult;
pub(crate) use fact_operational_bitmap::fact_operational_bitmap;
pub(super) use source_digest::source_digest;

#[cfg(test)]
mod fact_review_vector_tests;
