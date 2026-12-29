//! The test-only seam (`lib.rs` builds it for this crate's unit tests and
//! with the `test-support` feature). It holds the shared fakes and fixtures,
//! once each, and re-exports the crate-private internals the integration
//! group (tests/integration/*) reaches, so those tests name them as
//! `mootx01_cli::test_support::…`. Without the feature the module is absent,
//! and the crate's public API is what it is without it.
//!
//! `ScratchDir` is the scratch-path guard; `ConfigurationOverrideReset`
//! clears the estate catalog's configuration-directory override when a test
//! ends; `commands` and `community` follow
//! the crate's own module paths; `schema_step_fixtures` holds the estates the
//! upgrade schema step's unit and integration tests start from;
//! `required_models_fixture` holds the required-model step's demo package;
//! `set_legacy_base_override` points the estate adoption at a fabricated old
//! Windows base, so the adoption tests run on any host.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod backup_beside_setup;
pub mod commands;
pub mod community;
mod configuration_override_reset;
mod failing_reader;
mod install_tree_home_override;
mod picker_frame;
pub mod required_models_fixture;
pub mod schema_step_fixtures;
mod scratch_dir;

pub use crate::core::estate_adoption::CONFIGURATION_TEST_LOCK;
pub use crate::core::estate_adoption::set_legacy_base_override;
pub use backup_beside_setup::BackupBesideSetup;
pub use configuration_override_reset::ConfigurationOverrideReset;
pub use failing_reader::FailingReader;
pub use install_tree_home_override::InstallTreeHomeOverride;
pub use picker_frame::picker_frame;
pub use scratch_dir::ScratchDir;
