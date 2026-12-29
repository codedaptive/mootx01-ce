use serde::{Deserialize, Serialize};

use super::{FactShapeCatalog, FactSourceRevision, FactWorkBudget};
use crate::FactExtractionRequest;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapedFactRequest {
    pub request: FactExtractionRequest,
    pub source_revision: FactSourceRevision,
    pub catalog_id: String,
    /// None runs the complete shape recipe; Some selects focused template variants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_ids: Option<Vec<String>>,
    pub shape_ids: Vec<String>,
    pub language_hint: Option<String>,
    pub attribution: Option<String>,
    pub source_context: Option<String>,
    pub work_budget: FactWorkBudget,
    /// The source's access posture, which a judge that sends text off the
    /// device checks first (`FactJudge`). In-process only: never serialized,
    /// and a deserialized request is `LOCAL_ONLY`, so nothing it names can
    /// leave the device. Swift twin: `ShapedFactRequest.sourceAccess`.
    #[serde(skip)]
    pub source_access: crate::FactSourceAccess,
}

impl ShapedFactRequest {
    pub fn new(request: FactExtractionRequest, source_revision: FactSourceRevision,
        shape_ids: Vec<String>, work_budget: FactWorkBudget) -> Self {
        Self {
            request,
            source_revision,
            catalog_id: FactShapeCatalog::CATALOG_ID.to_owned(),
            shape_ids,
            template_ids: None,
            language_hint: None,
            attribution: None,
            source_context: None,
            work_budget,
            source_access: crate::FactSourceAccess::LOCAL_ONLY,
        }
    }
}
