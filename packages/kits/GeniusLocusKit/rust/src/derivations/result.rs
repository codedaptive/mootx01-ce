// result.rs: the derivation result envelope, its parts, the acceptance policy and preparation types.

mod derivation_acceptance_policy;
mod derivation_artifact_ref;
mod derivation_disposition;
mod derivation_preparation;
mod derivation_result;
mod derivation_result_part;
mod derivation_source_snapshot;
mod identifiers_are_ascii;
mod prepared_derivation_acceptance;
mod require_ascii_setting;

pub use derivation_acceptance_policy::DerivationAcceptancePolicy;
pub use derivation_artifact_ref::DerivationArtifactRef;
pub use derivation_disposition::DerivationDisposition;
pub use derivation_preparation::DerivationPreparation;
pub use derivation_result::DerivationResult;
pub use derivation_result_part::DerivationResultPart;
pub use derivation_source_snapshot::DerivationSourceSnapshot;
pub use prepared_derivation_acceptance::PreparedDerivationAcceptance;
pub(crate) use require_ascii_setting::require_ascii_setting;
