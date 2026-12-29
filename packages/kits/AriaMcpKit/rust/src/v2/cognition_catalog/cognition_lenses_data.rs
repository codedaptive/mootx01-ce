use serde::Serialize;

use super::CognitionToolDescriptor;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CognitionLensesData {
    pub tools: Vec<CognitionToolDescriptor>,
}
