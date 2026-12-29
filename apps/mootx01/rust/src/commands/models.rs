//! commands/models.rs — the model install path: a models manifest
//! (`models.json`) names each model package's release tarball, its sha256, its
//! weights ID and every file it holds; the installer fetches the tarball,
//! checks it, places the package at `<settingsDir>/models/<id>/` and writes any
//! `fact_extraction` key that selects it. `mootx01 models install` and the
//! `mootx01 upgrade` model step both run it.
//!
//! One install, in order:
//!   1. fetch the tarball beside the models directory (`https` through curl
//!      pinned to https, redirects included; `file` by copy);
//!   2. check its sha256 against the manifest (`core::release::sha256_hex`);
//!   3. refuse unsafe members by name (`core::release::validate_tarball_members`)
//!      and any member that is not a regular file or directory
//!      (`validate_member_types`);
//!   4. extract into a temporary sibling of the target and require its files to
//!      be exactly the manifest's, each of its pinned size and sha256; write the
//!      install record (`InstalledModelPackage`) there;
//!   5. validate the package with the activation's own code
//!      (`aria_mcp::process_model_runtime::validate_installed_package`), so a
//!      package the product would refuse is never placed, and an earlier good
//!      package survives a bad release;
//!   6. rename it into place (an earlier package is moved aside first and
//!      removed after) and write its keys.
//!
//! Index: every item lives in its own file in `models/`; this file holds the
//! `mod` lines and the re-exports that keep each `commands::models::` path.

mod compile_package;
mod compile_report;
mod compiled_with_gpu_rerun;
mod constants;
mod copy_capped;
mod curl_https;
mod fetch;
mod fetch_error;
mod install_outcome;
mod install_shipped_defaults;
mod installer;
mod keys;
mod line_after;
mod lines_after_defaults;
mod manifest_entry;
mod manifest_entry_weights_digest;
mod maximum_archive_bytes;
mod model_package_installer;
mod model_package_installer_install;
mod model_package_installer_stage_and_place;
mod models_manifest;
mod models_manifest_impl;
mod mootai_compile_run;
mod normalize_modes;
mod package_url;
mod ready_npu_providers;
mod refusal;
mod refuse_second_default;
mod remove_tree;
mod rename;
mod replacing_barred;
mod run;
mod run_ort_library;
mod settings_directory;
mod status_lines;
mod system_fetch;
mod validate;
mod validate_member_types;

pub use compile_package::CompilePackage;
pub use compile_report::CompileReport;
pub use compiled_with_gpu_rerun::compiled_with_gpu_rerun;
pub use constants::{KEPT_PREFIX, KINDS, PORT_RUNTIMES};
pub use copy_capped::copy_capped;
pub(crate) use curl_https::http_status;
pub use fetch::Fetch;
pub use fetch_error::FetchError;
pub use install_outcome::InstallOutcome;
pub use install_shipped_defaults::install_shipped_defaults;
pub use installer::installer;
pub use keys::Keys;
pub use manifest_entry::ManifestEntry;
pub use maximum_archive_bytes::maximum_archive_bytes;
pub use model_package_installer::ModelPackageInstaller;
pub use models_manifest::ModelsManifest;
pub use mootai_compile_run::mootai_compile_run;
pub use normalize_modes::normalize_modes;
pub use ready_npu_providers::ready_npu_providers;
pub use remove_tree::remove_tree;
pub use rename::Rename;
pub use run::run;
pub use run_ort_library::run_ort_library;
pub use settings_directory::settings_directory;
pub use status_lines::status_lines;
pub use system_fetch::system_fetch;
pub use validate::Validate;
pub use validate_member_types::validate_member_types;

#[cfg(test)]
mod tests;
