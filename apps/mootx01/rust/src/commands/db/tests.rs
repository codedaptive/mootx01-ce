use super::*;
use std::collections::VecDeque;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::MutexGuard;

use locus_kit::{EstateIdentityKeyStore, FileEstateIdentityKeyStore, SigningKey};
use persistence_kit::{InstallKeyBackup, INSTALL_KEY_FILE};
use crate::core::resident_marker::ResidentMarker;

/// The catalog's configuration directory is process-global, so the tests
/// serialize and point it at a scratch directory each. The lock is the
/// crate's one configuration-directory lock, shared with
/// `core::estate_adoption::tests`, which redirects the same global.
use crate::core::estate_adoption::CONFIGURATION_TEST_LOCK as TEST_LOCK;

mod support;
use support::*;

mod create;
mod register_open;
mod create_exit_codes;
mod delete_refusals;
mod delete_live_resident;
mod passwords;
mod estate_directory_refusals;
mod inside_tree;
mod provide_install_key;
mod create_cleanup;
mod create_key_cleanup;
mod delete_key_cleanup;
mod delete_identity_key;
mod delete_identity_warnings;
mod key_restored_notice;
mod registered_first_create;
mod registered_first_register;
