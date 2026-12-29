use super::MootAIBackend;

impl MootAIBackend {
    /// The package this backend runs.
    pub fn package_id(&self) -> &str { &self.package_id }
}
