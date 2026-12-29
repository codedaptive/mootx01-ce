use super::InMemoryEstateIdentityKeyStore;

impl InMemoryEstateIdentityKeyStore {
    /// Create an empty, process-local identity key store.
    pub fn new() -> Self {
        Self::default()
    }
}
