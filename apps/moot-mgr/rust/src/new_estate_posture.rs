mod new_estate_posture_source;
mod new_estate_posture_source_resolve;
mod obtain_directory_key;
mod reason_after_refused_create;
#[cfg(test)]
mod reason_after_refused_create_tests;

pub use new_estate_posture_source::NewEstatePostureSource;
pub(crate) use obtain_directory_key::obtain_directory_key;

/// The at-rest posture a new admin-plane SQLite estate is created with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewEstatePosture {
    Encrypted,
    Plaintext,
    Off,
}
