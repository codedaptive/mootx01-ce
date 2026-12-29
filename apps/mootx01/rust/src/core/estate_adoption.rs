//! core/estate_adoption.rs — index of the Windows base-directory adoption helper;
//! the pieces live in `core/estate_adoption/`.
//!
//! Provides `adopt_before_catalog_open`, which moves a pre-catalog Windows
//! install's data from the old base into the catalog's base directory before
//! any catalog open. This module is consumed by `core::estate_open`, which
//! sequences the adoption step before the catalog open for every command.
//! The funnel that every command uses is in `core::estate_open`, not here.
//!
//! A pre-catalog Windows install kept everything under `%LOCALAPPDATA%\MOOTx01`;
//! the catalog's base directory is `%LOCALAPPDATA%\com.mootx01.ce`. The
//! capsule that moves the old base lives in `genius-locus-kit-migrations`
//! (`windows_base_directory_adoption`); this module is the command layer's
//! single entry point to it.
//!
//! Why every command and not just `install` and `upgrade`: the rule says
//! "first run", and on Windows the first run after an upgrade is not a
//! command the operator typed. The Inno Setup installer swaps the executable
//! and the Scheduled Task fires `mootx01 serve --http auto` at the next
//! logon. That serve opens the catalog, creates
//! `%LOCALAPPDATA%\com.mootx01.ce\databases\default\`, and the post-install
//! `mootx01 install` then meets a `databases` collision it can only refuse.
//! The adoption has to be ahead of whichever command opens the catalog first,
//! so it is ahead of all of them.
//!
//! Cost on a machine with nothing to adopt: one `Option` that is `None`.
//! `legacy_windows_base_directory()` returns `None` on every non-Windows host
//! before touching the filesystem, and on Windows an adopted machine fails
//! `windows_base_adoption_pending` on one `read_dir`.

mod adopt_before_catalog_open;
#[cfg(any(test, feature = "test-support"))]
mod configuration_test_lock;
#[cfg(any(test, feature = "test-support"))]
mod legacy_base_override;
#[cfg(any(test, feature = "test-support"))]
mod set_legacy_base_override;

pub use adopt_before_catalog_open::adopt_before_catalog_open;
#[cfg(any(test, feature = "test-support"))]
pub use configuration_test_lock::CONFIGURATION_TEST_LOCK;
#[cfg(any(test, feature = "test-support"))]
pub use set_legacy_base_override::set_legacy_base_override;
