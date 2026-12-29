//! Process-wide warm-up of lattice_lib's FDC classifier, started by the first
//! estate admission.
//!
//! Why it exists: a capture of unclassified content (`udc_code == "000"`)
//! classifies through `eidetic_lib::lookup_no_record_with_kind`, and the first
//! FDC call in a process builds the bundle from the pinned lexicon, frame and
//! signatures. The load takes seconds, and far longer under heavy load.
//! Without this warm-up the first capture pays it inside the request.
//!
//! Why a dedicated OS thread: `eidetic_lib::warm` blocks its thread for the
//! whole load. The coordinator is a synchronous struct with no async runtime,
//! and a host may call it from an async executor's worker threads (a tokio
//! worker, for example). A worker that ran the load itself, or joined a thread
//! running it, would sit blocked on lattice_lib's `OnceLock` for the whole
//! build. The load therefore runs on its own named `std::thread`, which is
//! never an executor worker, and the admission that starts it returns without
//! waiting. GLK has no async runtime, so the load gets a dedicated thread
//! rather than an executor's blocking pool.
//!
//! Why process-wide and not per estate: lattice_lib holds the bundle in one
//! process-global `OnceLock`. `start_once` spawns the load on the first call in
//! a process; every later admission returns after one atomic compare-exchange.
//! A capture that arrives while the load runs blocks on that same `OnceLock`
//! and does not build the bundle a second time.
//!
//! Missing artifacts fail loud at the first admission: `eidetic_lib::warm`
//! panics when the bundled FDC artifacts did not load, and a panic on a spawned
//! thread would otherwise end only that thread. The warm-up thread aborts the
//! process instead, so a binary built without its canon stops at the first
//! estate open rather than at the first capture. There is no availability
//! pre-check on the open path; the warm-up is the check.

#[cfg(any(test, feature = "test-seams"))]
mod has_started;
#[cfg(any(test, feature = "test-seams"))]
mod is_complete;
mod phase;
mod start_once;

#[cfg(any(test, feature = "test-seams"))]
pub use has_started::has_started;
#[cfg(any(test, feature = "test-seams"))]
pub use is_complete::is_complete;
pub(crate) use start_once::start_once;
