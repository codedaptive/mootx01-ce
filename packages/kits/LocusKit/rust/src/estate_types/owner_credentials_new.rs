use super::OwnerCredentials;

impl OwnerCredentials {
    /// Create credentials with the given identifier.
    pub fn new(owner_identifier: impl Into<String>) -> Self {
        Self {
            owner_identifier: owner_identifier.into(),
        }
    }
}
