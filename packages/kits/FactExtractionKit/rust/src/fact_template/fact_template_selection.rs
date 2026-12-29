use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FactTemplateSelection {
    pub template: String,
    pub variant: Option<String>,
}
impl FactTemplateSelection {
    pub fn key(&self) -> String {
        self.variant
            .as_ref()
            .map(|v| format!("{}.{v}", self.template))
            .unwrap_or_else(|| self.template.clone())
    }
}
