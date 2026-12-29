//! `FinderClassify`: one member classification, as the selector calls it.
use fact_extraction_kit::FactFinderMember;
use model_runtime_kit::{ClassificationRequest, RuntimeClassification, RuntimeFailure};

/// One member classification: the seed member's directory name, its kind and
/// the request, answered by that member's runtime.
pub type FinderClassify =
    dyn Fn(&str, FactFinderMember, &ClassificationRequest) -> Result<RuntimeClassification, RuntimeFailure> + Send + Sync;
