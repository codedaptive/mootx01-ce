#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialedFetch { Fetched, NoCredentials, Missing, CredentialsRefused }
