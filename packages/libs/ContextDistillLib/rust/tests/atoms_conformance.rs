//! Atoms fixture pin (5 rows).
//!
//! Full atom list (all IntentAtom fields + SpeakerTurn fields) for the 5
//! fixture rows (one per shape.primary) must match the pinned
//! atoms-fixture-v22.json output from the Python oracle. The subset check over
//! all four beds is in validation/atoms_conformance/beds.rs.
//!
//! # No regex
//! All pattern matching delegates to crate::scanners and crate::shape
//! hand-written scanners.  No regex crate is used.

mod support;

mod fixture_pin;
