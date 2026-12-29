// Module index, no code: its 54-line doc, 86 `use`/`mod` lines and their attributes take it past 150 lines.
//! commands/db.rs — §4.4: estate lifecycle through the catalog: create,
//! register, unregister, list, open (activate), delete; and the install's
//! sensitivity-tier passwords: set-password.
//!
//! An estate is a directory holding its files and its manifest (`estate.json`);
//! its registered name need not match the directory's leaf. `EstateCatalog` knows
//! where estates are. Create and register ask the catalog's registered lookup
//! first and refuse a match. For an unmatched value, a bare
//! name means the default database location under the configuration directory;
//! a pathname means exactly that place.
//!
//!   db create <name>            create at the default location and register it
//!   db create <dir>/<name>      create at that place, unregistered and therefore
//!                               plaintext (`--no-encrypt` required); `--db
//!                               <dir>/<name>` attaches it
//!   db register <value>         register an estate that already exists
//!   db unregister <name>        forget a registered estate; files untouched
//!   db list                     the catalog, active first, with the active and
//!                               mounted estates marked
//!   db open <name>              make a registered estate the active one
//!   db mount <name>             add a registered estate to the mounted list; a
//!                               resident serves it from its next start
//!   db unmount <name>           remove a registered estate from the mounted list
//!   db delete <name>            remove a registered estate's files, key and
//!                               record, after the owner's secret-tier password
//!   db set-password <tier>      set or change the restricted or secret password
//!
//! ## Owner authentication and tier passwords (ADR-025)
//!
//! Removing an estate is an elevated command. On this port elevated means the
//! owner's secret-tier password, checked through `unlock_authority::
//! verify_owner`, not OS root. `delete` asks for it after the existence,
//! default, active-estate and mounted-estate checks and before the typed
//! confirmation or any file is touched; `--yes`/`-y` skips only the typed
//! confirmation, never the password. With no secret password set, delete refuses
//! and names `mootx01 db set-password secret`.
//!
//! After authentication and confirmation, delete checks the lexical estate
//! directory and file containment, then refuses a live resident named by that
//! directory's `estate.pid` before reading the UUID or disposing of any key.
//! A stale marker goes with the other estate entries. Writers without a marker
//! are not detected; every writer must be stopped before deleting an estate.
//!
//! The two passwords belong to the install (one sidecar in the configuration
//! directory), not to one estate, so `create` asks only for a tier that has
//! none yet. On a terminal it prompts for each such tier: a non-empty entry,
//! typed twice, matching; there is no skip, because leaving tiers sealed is
//! what `--no-sensitive-tiers` is for. With stdin not a terminal and no flag,
//! the estate is created with those tiers sealed (ADR-025's fail-closed state,
//! and scripted creates keep working) and a notice names
//! `mootx01 db set-password restricted|secret`. `set-password` asks for the
//! current password first when the tier already has one.
//!
//! An aborted delete prints "Aborted." and exits 0.

use std::cell::Cell;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use genius_locus_kit::estate_format::EstateFormatVersion;
#[cfg(test)]
use genius_locus_kit::estate_format::EstateFormatStore;
use genius_locus_kit::{
    EstateBackend, EstateCatalog, EstateCatalogNames, EstateManifest, EstateManifestEncryption,
    EstateOpenPosture, EstateOpenPostureError, EstateRecord, EstateRecordKind, EstateSelector, ENCRYPTION_PENDING_NOTICE,
};
use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit_migrations::{composite_schema_version, iso8601_utc, MigrationChainExt};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{
    remove_install_key, InstallKeyBackup, InstallKeySource,
    INSTALL_KEY_FILE,
};
use uuid::Uuid;

#[cfg(test)]
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

use crate::cli::DbCommand;
use crate::core::sensitivity_hashes::{self, tier_word, SensitivityHashes, TierHash};
use crate::core::unlock_authority::{self, OwnerAuthError};
use crate::exit;

mod run;
pub(crate) mod open_catalog;
mod record_for;
mod password_reader;
mod tier_entry;
mod tier_plan;
mod set_password_hint;
mod settle_tiers;
mod read_new_password;
mod key_notices;
mod key_origin;
mod key_restored_notice;
mod provided_key;
mod provide_install_key;
mod refuse_unless_estate_directory;
mod remove_estate_files_then_key;
#[cfg(test)]
mod create_cleanup_hooks;
mod create;
mod provision_database;
mod missing_manifest_message;
mod unregistered_message;
mod register;
mod unregister;
mod encryption_pending_notice;
mod print_encryption_pending;
mod list;
mod open;
mod mount;
mod unmount;
mod confirm_on_stdin;
mod read_estate_id_for_delete;
mod delete;
mod set_password;

pub use run::run;
pub(crate) use open_catalog::open_catalog;
use record_for::record_for;
use password_reader::PasswordReader;
pub(crate) use tier_entry::TierEntry;
use tier_plan::TierPlan;
use set_password_hint::SET_PASSWORD_HINT;
use settle_tiers::settle_tiers;
use read_new_password::read_new_password;
pub(crate) use key_notices::{KEY_RESTORED_NOTICE, KEY_UNUSABLE_NOTICE};
pub(crate) use key_origin::KeyOrigin;
pub(crate) use key_restored_notice::key_restored_notice;
pub(crate) use provided_key::ProvidedKey;
pub(crate) use provide_install_key::provide_install_key;
use refuse_unless_estate_directory::refuse_unless_estate_directory;
use remove_estate_files_then_key::remove_estate_files_then_key;
use create::create;
pub use provision_database::provision_database;
use missing_manifest_message::missing_manifest_message;
use unregistered_message::unregistered_message;
use register::register;
use unregister::unregister;
use encryption_pending_notice::encryption_pending_notice;
use print_encryption_pending::print_encryption_pending;
use list::list;
use open::open;
use mount::mount;
use unmount::unmount;
use confirm_on_stdin::confirm_on_stdin;
pub(crate) use read_estate_id_for_delete::read_estate_id_for_delete;
use delete::delete;
use set_password::set_password;

#[cfg(test)]
mod tests;
