//! Event-time ties use body bytes for ordering, independently of hydration.
//!
//! The tests live under `recall_tie_order/`, one file per behaviour; the shared helpers are in `support.rs`.

mod support;
mod every_level;
mod tie_read;
