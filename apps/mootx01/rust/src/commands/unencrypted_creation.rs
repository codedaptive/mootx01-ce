use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnencryptedCreation {
    Plaintext,
    Off,
}

impl UnencryptedCreation {
    pub(crate) fn notice(self, command: &str, name: &str, directory: &Path) -> String {
        let created = format!("mootx01 {command}: created estate '{name}' UNENCRYPTED at {}.", directory.display());
        match self {
            Self::Plaintext => format!("{created} Run `mootx01 upgrade` at any time to encrypt it."),
            Self::Off => created,
        }
    }
}

#[cfg(test)]
#[path = "unencrypted_creation_tests.rs"]
mod tests;
