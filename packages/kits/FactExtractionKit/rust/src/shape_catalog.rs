//! Shared canonical shape catalog (fact-shapes v1). The Swift and Rust catalogs
//! carry the same definition and digest; changes require a new digest/version.

mod fact_batch_cancellation;
mod fact_shape;
mod fact_shape_capability;
mod fact_shape_catalog;
mod fact_shape_coverage;
mod fact_source_revision;
mod fact_work_budget;
mod shaped_fact_candidate;
mod shaped_fact_extractor;
mod shaped_fact_outcome;
mod shaped_fact_request;
mod shaped_fact_result;

pub use fact_batch_cancellation::FactBatchCancellation;
pub use fact_shape::FactShape;
pub use fact_shape_capability::FactShapeCapability;
pub use fact_shape_catalog::FactShapeCatalog;
pub use fact_shape_coverage::FactShapeCoverage;
pub use fact_source_revision::FactSourceRevision;
pub use fact_work_budget::FactWorkBudget;
pub use shaped_fact_candidate::ShapedFactCandidate;
pub use shaped_fact_extractor::ShapedFactExtractor;
pub use shaped_fact_outcome::ShapedFactOutcome;
pub use shaped_fact_request::ShapedFactRequest;
pub use shaped_fact_result::ShapedFactResult;
