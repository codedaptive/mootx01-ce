//! Upgrade convergence debt, resumption and permission preservation.
//! Integration group: real files / a real process, and the `ssc-facts-backfill`
//! step's decisions run against fakes.

extern crate sqlcipher;

#[path = "../../upgrade_real_entry/support.rs"]
mod support;
mod basis_retrain_caller;
mod debt_ledger_file;
mod permissions_survive;
mod resident_finding_read;
mod ssc_facts_convergence;
mod ssc_facts_convergence_support;
mod ssc_facts_resume_file;
mod ssc_facts_route_resume;
