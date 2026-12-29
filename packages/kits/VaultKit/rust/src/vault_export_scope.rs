//! VaultExportScope — controls which drawers are included in an export.
//!
//! Each scope maps to a `Filter` chain applied by `DrawerMapping::export`.
//! The recall evaluator supplies
//! per-axis defaults for any axis not addressed by the chain.
//!
//! ## Privacy-tier enforcement
//!
//! Sensitivity is NOT part of `filter_chain()` — the bulk channel enforces
//! the tier rules itself so drawer exclusions are counted, never silent:
//!
//! - **Secret tier** (`Secret`) NEVER rides bulk export, under every scope.
//! - **Private tier** (`Restricted`) is excluded by default; only the
//!   explicit `BelievedIncludingPrivate` scope includes it
//!   (`includes_private_tier()`). Selecting that scope is ungated. VAULTKIT_SPEC
//!   invariant I-4 names the owner-key ceremony, access-surface work outside
//!   VaultKit, as its gate.
//! - **Normal tier** (`Normal` + `Elevated`) exports freely.
//!
//! `DrawerMapping::export` recalls with an explicit
//! `Filter::SensitivityAtMost(Secret)` appended (suppressing the
//! evaluator's implicit `Elevated` ceiling so every tier is visible), then
//! partitions by tier predicates and reports per-tier exclusion counts.

mod vault_export_scope_impl;
mod vault_export_scope_type;

pub use vault_export_scope_type::VaultExportScope;

#[cfg(test)]
#[path = "vault_export_scope/vault_export_scope_tests.rs"]
mod tests;
