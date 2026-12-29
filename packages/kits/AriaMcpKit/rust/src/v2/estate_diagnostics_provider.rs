//! Direct selected-surface adapter for typed estate diagnostics.
//!
//! Each snapshot branch opens only the lower-kit reads needed by that one
//! operation. In particular, liveness uses `mount_state` alone: it never
//! scans drawers, facts, or the audit log.

mod selected_estate_diagnostics_authority;
mod selected_estate_diagnostics_authority_estate_diagnostics_authority;
mod selected_estate_diagnostics_authority_impl;
mod selected_estate_diagnostics_authority_readers;
mod selected_estate_diagnostics_authority_timing;
#[cfg(test)]
mod shared_content_migration_tests;

pub use selected_estate_diagnostics_authority::SelectedEstateDiagnosticsAuthority;
