use serde::{Deserialize, Serialize};
use crate::ModelPackageDescriptor;

/// `classifierLoad`: load one package in the classifier worker. The descriptor
/// is the one the parent's manager admitted; a judge also names the library
/// digest its package was validated against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassifierLoad {
    pub descriptor: ModelPackageDescriptor,
    #[serde(default, rename = "judgeTemplateSha256", skip_serializing_if = "Option::is_none")]
    pub judge_template_sha256: Option<String>,
}
