//! commands/preference/provisioned_estate.rs — the estate `estate_path` resolved and provisioned.

use std::path::PathBuf;

use crate::commands::unencrypted_creation::UnencryptedCreation;

pub(crate) struct ProvisionedEstate {
    pub(crate) path: PathBuf,
    pub(crate) directory: PathBuf,
    pub(crate) name: String,
    pub(crate) created_unencrypted: Option<UnencryptedCreation>,
}
