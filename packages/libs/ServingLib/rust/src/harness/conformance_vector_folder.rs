use std::collections::BTreeMap;

use super::HarnessError;

pub trait ConformanceVectorFolder: Send + Sync {
    fn vector_files(&self) -> Result<BTreeMap<String, Vec<u8>>, HarnessError>;
}
