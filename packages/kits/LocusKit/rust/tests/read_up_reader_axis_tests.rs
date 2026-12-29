//! R-128 read-up reader axis. Three LocusKit readers decode a sensitivity or a
//! state raw on the read-up path, and each must fail closed on every raw a
//! 6-bit field can hold (0..=63):
//!
//! - the expunge unlock, which reads the target's and each lineage sibling's
//!   sensitivity tier UP (`AdjectiveSensitivity::from_raw_upward`) and reads an
//!   undeclared state raw as Rejected, tombstoning it as it does a Rejected row;
//! - the tunnel stamp (`stamped_tunnel`), which stores the highest endpoint
//!   tier read UP, and refuses a caller tier that is not one of the four tiers;
//! - the tunnel repair (`stamp_tunnel_adjective_bitmap`), which keeps the stored
//!   tier read UP as a floor and refuses an undeclared caller tier without
//!   writing anything.
//!
//! The expected tiers are written out in `support.rs` (`tier_up`), not derived
//! from the decoder, so a reader that decodes an off-tier raw differently fails
//! here. A Swift twin asserts the same expectations over the same raws.
//!
//! Every fixture is an in-memory estate. The readers live once, in
//! `DrawerStoreCore`, which both `InMemoryDrawerStore` and `SqliteDrawerStore`
//! wrap, so the SQLite store runs the same reader code. These fixtures do not
//! exercise the SQLite storage backend itself.
//!
//! The tests live under `read_up_reader_axis_tests/`, one file per reader vector; the shared
//! fixtures and the expected-outcome views are in `support.rs`.

mod support;
mod expunge_target_sensitivity;
mod expunge_sibling_sensitivity;
mod expunge_state;
mod tunnel_stamp;
mod tunnel_repair;
