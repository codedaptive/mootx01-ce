//! The one integration-test program for the moot-bridge crate. Every file in this directory
//! is a module of this program instead of its own executable, so the crate links one test
//! binary, not one per file.
//!
//! Modules:
//!   - child_wait: shared bounded child waits and pipe drains, with timeout/cleanup proofs.
//!   - frame_cap: the 4 MiB client-frame cap and the 16 MiB backend-reply cap, tested at each
//!     boundary and one byte over, driven through stub backends.
//!   - frame_rejection: client frames the bridge must refuse, the startup handshake, and
//!     notification-failure diagnostics, driven through stub backends.
//!   - mirror_confirmation: the write-confirmation step wired through the server.
//!   - unit: pure-logic tests (config decode, classify, translate, stats, command parsing).
//!   - write_confirmation: the shared W1-W15 write-confirmation vectors.
//!   - scratch: the `ScratchDir` helper shared by frame_rejection, mirror_confirmation,
//!     frame_cap and child_wait.
//!
//! No shared lock module. The tests here change no process-wide state: none writes the
//! environment or changes the working directory, none uses a static, and none binds a fixed
//! port. Tests pass child-specific environment as a command-string prefix (frame_rejection,
//! mirror_confirmation, frame_cap), never through the test process's own environment.
//! Each scratch path carries the process id plus a
//! per-module prefix. A new test that does touch
//! process-wide state must add a lock module here and take it, not rely on test order.
//!
//! Run one module's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
//! file is added here as `mod <file>;`; the manifest sets `autotests = false`, so a file
//! that is not listed does not run.

#[cfg(unix)]
mod child_wait;
mod frame_cap;
#[cfg(unix)]
mod frame_cr;
mod frame_rejection;
#[cfg(unix)]
mod mirror_confirmation;
#[cfg(unix)]
mod scratch;
#[cfg(unix)]
mod stub_program;
#[cfg(unix)]
mod stub_rig;
mod unit;
mod write_confirmation;
