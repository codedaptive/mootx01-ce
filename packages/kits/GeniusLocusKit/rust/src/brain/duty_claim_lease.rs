//! duty_claim_lease.rs — the lease a duty claim is made under.
//!
//! A claimed duty job sits in flight until its claimer replies. Every claim of
//! a duty's jobs (`drain_duty`, `claim_duty_jobs`) is made under the
//! heartbeated stream lease `duty-claim-<wire name>`, taken through the queue
//! checkpoint store and held until the claimed jobs are replied. A claimer
//! that dies stops its heartbeat, so its lease is absent or stale while its
//! jobs stay in flight; a mount that can take the lease therefore knows every
//! in-flight job on that stream is an orphan and resets it to new
//! (`reclaim_unheld_duty_streams`). A lease another live process holds means
//! its claims are live, and that stream is left alone.

#[allow(clippy::module_inception)]
mod duty_claim_lease;
mod duty_claim_leases;
mod estate_coordinator_claim_leases;

pub(crate) use duty_claim_lease::DutyClaimLease;
pub(crate) use duty_claim_leases::DutyClaimLeases;
