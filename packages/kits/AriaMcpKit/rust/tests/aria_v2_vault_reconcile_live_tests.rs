//! Durable reconcile coverage through the selected-v2 public dispatcher.
//!
//! The vault and manifest are test fixtures. Every operation under test enters
//! through `moot_vault_reconcile`, whose live path is the selected catalog,
//! `v2::data_mobility_lower`, and `vault_reconcile_snapshot`.
//!
//! The tests live in `aria_v2_vault_reconcile_live_tests/`: one file per behaviour,
//! with the `args!` macro, the vault fixtures and the reconcile helpers in
//! `support.rs`. This module is loaded by `#[path]`, so each piece names its file;
//! `support` is declared first, with `#[macro_use]`, so every piece sees `args!`.

#[macro_use]
#[path = "aria_v2_vault_reconcile_live_tests/support.rs"]
mod support;

#[path = "aria_v2_vault_reconcile_live_tests/apply.rs"]
mod apply;
#[path = "aria_v2_vault_reconcile_live_tests/cross_estate.rs"]
mod cross_estate;
#[path = "aria_v2_vault_reconcile_live_tests/dry_run.rs"]
mod dry_run;
#[path = "aria_v2_vault_reconcile_live_tests/jobs.rs"]
mod jobs;
#[path = "aria_v2_vault_reconcile_live_tests/refusals.rs"]
mod refusals;
#[path = "aria_v2_vault_reconcile_live_tests/status.rs"]
mod status;
