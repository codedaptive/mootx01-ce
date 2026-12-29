use super::{FactQualificationDisposition, FactQualificationResult};
use crate::ShapedFactRequest;

#[derive(Debug, Clone, PartialEq)]
pub struct FactQualificationPlan {
    pub disposition: FactQualificationDisposition,
    pub extraction_request: Option<ShapedFactRequest>,
    pub coverage_complete: bool,
    pub qualification_result: Option<FactQualificationResult>,
    pub policy_profile_id: String,
    pub reason: Option<String>,
}
