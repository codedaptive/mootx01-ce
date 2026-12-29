
// On-disk layout of the configuration directory and each estate directory.
//
// - The configuration directory is computed from the platform and the
//   product identity (`moot_product_identity::storage::configuration_directory`),
//   never passed in, stored or moved. It holds `estatecatalog.json`.
// - The default database location is recorded inside the catalog file as an
//   absolute path, `<configuration>/databases` on first run. Bare estate
//   names resolve under it. `move_default` refuses in this version.
// - What each open writes: `open()` and `open_selecting` create the catalog
//   file (and the configuration directory) on a first run; `open_frozen()`
//   and `open_frozen_selecting`, the frozen posture's opens, never write and,
//   with no catalog file, return the first-run catalog in memory.
// - Registered records live in the file; transient records come from
//   `--db <path>/<name>` for one invocation and are never written.
// - A record names its backend: SQLite (the default) keeps the database in
//   the directory; PostgreSQL keeps it at a connection string on the record.
// - `--db <value>` and `register <value>` share `EstateSelector`: the value
//   splits into a path and a name (the last component). A bare `~` or a
//   leading `~/` is the process home; `~user` is a literal component (Linux
//   conventions, no user-database lookup). `registered_record_selecting`
//   answers whether a value names a registered estate, by name or by the
//   canonical path of its directory, and `open_selecting` asks it first: a
//   registered name, or a path that is a registered record's directory,
//   selects that record; any other path attaches a transient record at
//   `path/name/`; an unregistered bare name is refused.
//
// Paths are `std::path::PathBuf`s; `normalize` resolves them lexically, never touching the filesystem.
//
// Windows case probes need narrowly isolated unsafe kernel32 FFI because stable
// std does not expose the full Windows file ID. File owns the metadata-only,
// final-reparse-point handles and retains them through identity comparison.
// Test-only FFI sets the case rule of an empty scratch directory, never global
// policy or privileges. Each unsafe call documents its ABI and buffer lifetime.

use std::path::PathBuf;

mod cannot_tell_whether_present;
mod canonical_directory;
mod catalog_entry;
mod catalog_file;
mod check_remove;
mod comparable;
mod configuration_directory;
mod create_and_load;
mod estate_backend;
mod estate_catalog_error;
mod estate_catalog_names;
mod estate_manifest;
mod estate_manifest_encryption;
mod estate_manifest_encryption_for_config;
mod estate_record;
mod estate_record_kind;
mod estate_selector;
mod file_identity;
mod fold;
mod install_tree;
mod lexical_directory_key;
mod link_limit;
mod locations;
mod lookup;
mod manifest;
mod manifest_is_empty;
mod matching_sqlite_record;
mod moot_tree_home;
mod mounted;
mod names_are_case_insensitive;
mod normalize;
mod open;
mod pick_install_tree_home;
mod refuse_flat_layout;
mod refuse_inside_install_tree;
mod refuse_inside_install_tree_of;
mod removable_position;
mod remove_manifest;
mod rename_saving;
mod resolve;
mod resolve_existing_prefix;
mod resolve_through_links;
mod save;
mod unlink_manifest;
mod unlink_verified_manifest;
mod update;
mod write_atomically;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod remove_manifest_test_support;
#[cfg(test)]
mod open_and_load_tests;
#[cfg(test)]
mod registry_tests;
#[cfg(test)]
mod rename_tests;
#[cfg(test)]
mod relocate_tests;
#[cfg(test)]
mod registered_only_tests;
#[cfg(test)]
mod check_remove_tests;
#[cfg(test)]
mod registered_selection_tests;
#[cfg(test)]
mod case_probe_tests;
#[cfg(test)]
mod manifest_tests;
#[cfg(test)]
mod mounted_tests;
#[cfg(test)]
mod remove_manifest_tests;
#[cfg(test)]
mod remove_manifest_bound_refusal_tests;
#[cfg(test)]
mod remove_manifest_bound_lexical_tests;
#[cfg(test)]
mod remove_manifest_bound_spelling_tests;
#[cfg(test)]
mod under_tree_tests;
#[cfg(test)]
mod estate_manifest_encryption_for_config_tests;

pub use estate_catalog_names::EstateCatalogNames;
pub use estate_record_kind::EstateRecordKind;
pub use estate_backend::EstateBackend;
pub use estate_record::EstateRecord;
pub use estate_manifest_encryption::EstateManifestEncryption;
pub use estate_manifest::EstateManifest;
pub use estate_catalog_error::EstateCatalogError;
pub use estate_selector::EstateSelector;
pub(crate) use normalize::normalize;
pub(crate) use catalog_file::CatalogFile;
pub(crate) use catalog_entry::CatalogEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateCatalog {
    /// The default database location, read from the file. Absolute. Bare
    /// estate names resolve under it. Changed only by `move_default`.
    pub default_location: PathBuf,
    /// The registered estates. Index zero is the active estate.
    records: Vec<EstateRecord>,
    /// The stored `mounted` list: registered names in mount order, no
    /// repeats. It may name the current default (after an activate); the
    /// default is mounted whether or not it is listed, so `mounted()` puts it
    /// first and drops it from the rest.
    mounted_names: Vec<String>,
}
