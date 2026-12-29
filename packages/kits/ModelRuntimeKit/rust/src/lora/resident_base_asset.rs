use super::ResidentBaseStep;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidentBaseAsset {
    pub step: ResidentBaseStep,
    pub path: String,
    pub function: Option<String>,
    pub files: Vec<crate::PinnedFile>,
}
