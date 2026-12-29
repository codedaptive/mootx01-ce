mod fact_grounding_rejection;
mod fact_grounding_report;
mod fact_grounding_validator;
mod fact_grounding_validator_validate_scoped;
mod fact_search_projection;
mod grounding_text;

pub use fact_grounding_rejection::FactGroundingRejection;
pub use fact_grounding_report::FactGroundingReport;
pub use fact_grounding_validator::FactGroundingValidator;
pub use fact_search_projection::FactSearchProjection;

#[cfg(test)]
use grounding_text::grounding_tokens;

/// One token definition in both ports:
/// the shared fixture `Tests/Conformance/grounding_tokens_v1.json`. Swift twin:
/// `SourceAttributionProofTests.groundingTokensMatchTheSharedFixture`.
#[cfg(test)]
mod grounding_tokens_conformance;
