//! `control_channel` unit tests, one file per behaviour under `tests/`; the accept-thread
//! and deadline tests share `tests/support.rs`.

mod deadline;
#[cfg(unix)]
mod uds_ops;
#[cfg(unix)]
mod rearm;
mod support;
#[cfg(unix)]
mod lifecycle;
#[cfg(unix)]
mod held_stop;
#[cfg(unix)]
mod accept_gate;
