use super::IdentityPosture;

impl std::fmt::Debug for IdentityPosture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Off => f.write_str("Off"),
            Self::Federating { identity_folder } => f.debug_struct("Federating")
                .field("identity_folder", identity_folder).finish(),
            Self::FederatingWithStore(_) => f.write_str("FederatingWithStore(..)"),
        }
    }
}
