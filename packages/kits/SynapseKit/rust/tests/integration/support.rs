//! The one setup module of the integration program: the fixtures its test
//! files share. It holds no tests. Each rig is a module of its own because the
//! two storage compositions define the same names (`Rig`, `MODEL`, `engram`,
//! `inputs`) with different shapes.
//!
//! - `shadow_mutation_rig`: a SQLite or InMemory estate behind a row-logging
//!   `TapStorage` and a `HeldObserver`, for the shadow mutation worker tests.
//! - `held_observer`: that rig's `HeldObserver`, a `vectors` change stream a
//!   test can hold and release.
//! - `on_worker`: `on_worker`, which tells that rig's row log whether the
//!   commit worker made a call.
//! - `tap`: that rig's `impl Tap`, the row log's record, length and worker
//!   count.
//! - `rig_top`: that rig's `Rig::top`, the best binary hit a test reads.
//! - `shared_resident_rig`: an InMemory estate behind `ForeignCommitStorage`
//!   and a `GatedObserver`, for the shared resident recovery tests.
//!
//! `shadow_mutation_rig`, `held_observer`, `on_worker` and `rig_top` copy
//! their fixtures from the helper modules of tests/shadow_mutation_transaction_tests/
//! (`Rig::top` from rig_writes.rs, `HeldObserver` from held_observer.rs,
//! `on_worker` from fixtures.rs among them; `Tap` and `tap` are
//! not a copy: the unit `Tap` logs `Io` entries and arms hooks, this one logs
//! one `bool` per call): the unit `main`
//! program and this `integration` program are separate test binaries and
//! cannot share a module.

pub(crate) mod held_observer;
pub(crate) mod on_worker;
pub(crate) mod open_refusal_rig;
pub(crate) mod rig_top;
pub(crate) mod shadow_mutation_rig;
pub(crate) mod shared_resident_rig;
pub(crate) mod tap;
