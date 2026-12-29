use super::LoraTensor;

#[derive(Clone, Debug, PartialEq)]
pub struct LoraAdapter {
    pub adapter_id: String,
    pub rank: u32,
    pub alpha: f64,
    pub templates: Vec<String>,
    pub tensors: Vec<LoraTensor>,
    pub installed_bytes: i64,
}
