//! Fail-closed decode of the adjective axes (cookbook §2.3 bitmap fields).
//! A raw value that is not a declared case decodes to the fail-closed case of
//! its axis: `State` to `Rejected` (32), `Trust` to `Ambient` (6), and
//! `AdjectiveSensitivity` to `Secret` (48). A declared raw decodes to itself.
//! Every fail-closed accessor of these axes goes through `from_raw`, so the rule is
//! checked at the enum, at the Drawer, KGFact, Tunnel and Proposal accessors,
//! and at the estate accept gate.
//!
//! The tests live in `adjective_fail_closed_decode_tests/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod enum_decode;
mod entity_accessors;
mod accept_gate;
