use super::ModelPackageDescriptor;

impl ModelPackageDescriptor {
    pub fn decode_json(bytes: &[u8]) -> Result<ModelPackageDescriptor, serde_json::Error> {
        serde_json::from_slice(bytes)
    }
}
