use super::LoraRole;

pub const LORA_FLOAT16: &str = "float16";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoraInputSpec {
    pub name: String,
    pub layer: usize,
    pub projection: String,
    pub role: LoraRole,
    pub shape: Vec<usize>,
    pub dtype: String,
}
