//! commands/drain.rs — `mootx01 drain`, the FINISHER (GENIUSLOCUSKIT_SPEC
//! § DUTY_LIFECYCLE). Run attached by an operator or a script; a stdio
//! `serve` spawns nothing. It opens the estate (which eager-mounts the
//! Corpus's lease-gated drain worker), waits until the ingest queue is empty,
//! then pays the settle loop for every row-debt duty in `DRAIN_SETTLE_ORDER`
//! until each lane owes nothing or a batch pays nothing, one progress line per
//! batch on stderr. While the Merkle root rebuild is still owed it closes the
//! estate and exits with failure, without its last line. Before its last line it
//! closes the estate, so the SQLite write-ahead logs are checkpointed and
//! removed (`*-wal` / `*-shm` gone) and the estate directory can be stashed;
//! nothing it started is still running. The encode lease keeps it from
//! double-draining against a resident; each duty batch runs under its own
//! claimed queue job.

mod close_estates;
mod drain_roots_still_owed;
mod drain_settle_order;
mod manifest_refresh_line;
mod owner;
mod pay_settle_order;
mod refresh_manifest;
mod run;
mod run_with;
mod wal_sidecars;

// `run_with` names this sibling module as `super::…`; importing it here keeps that path resolving.
use super::drain_mootai_absent_line;

pub use run::run;
pub use run_with::run_with;
pub(crate) use wal_sidecars::wal_sidecars;

#[cfg(test)]
mod tests;
