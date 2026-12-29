use crate::RuntimeFailure;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidentStepLayout {
    names: Vec<String>,
    shape: Vec<usize>,
    element_type: String,
    extend_chunk_length: Option<usize>,
}

impl ResidentStepLayout {
    pub const STATE_NAMES: [&'static str; 2] = ["cache_k", "cache_v"];
    pub const PRESENT_PREFIX: &'static str = "present_";

    pub fn new(
        names: Vec<String>,
        shape: Vec<usize>,
        element_type: String,
        extend_chunk_length: Option<usize>,
    ) -> Result<Self, RuntimeFailure> {
        if shape.len() != 5
            || shape.contains(&0)
            || element_type != super::LORA_FLOAT16
            || extend_chunk_length == Some(0)
        {
            return Err(RuntimeFailure::AssetMismatch);
        }
        Ok(Self { names, shape, element_type, extend_chunk_length })
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    pub fn element_type(&self) -> &str {
        &self.element_type
    }

    pub fn extend_chunk_length(&self) -> Option<usize> {
        self.extend_chunk_length
    }

    pub fn kv_max(&self) -> usize {
        self.shape[3]
    }
}
