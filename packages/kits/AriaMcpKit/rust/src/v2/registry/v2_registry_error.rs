//! Why an effective registry could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2RegistryError {
    DuplicateIdentity(String),
    DuplicatePublicName(String),
    DuplicateDirectoryRecord(String),
}
