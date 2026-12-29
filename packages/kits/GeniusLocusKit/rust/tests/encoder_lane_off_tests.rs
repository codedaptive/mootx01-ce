//! An estate whose `encoder_models` registry holds no active row has its
//! encoder lane OFF (ruling 2026-09-28: only one encoder is ever on, there is
//! no substitute). The span-encode duty and the fact-vector pass stop while
//! no encoder is registered: they ask the resolver for no model, register no
//! encoder and write no row under any model id (not the floor model, not the
//! bundled one); the drawer and the fact stay owed and both drain lanes read
//! `encoder off: no active encoder recorded`. Once the bundled row is seeded,
//! the public activation entry asks for exactly that model and the debt pays
//! under it.
//!
//! Failure modes: a substitute model (the floor) encoding rows the estate
//! never recorded, or the duty quietly reseeding the registry.
//!
//! Twin of Swift `EncoderLaneOffTests.noActiveEncoderRowKeepsTheLaneOff`
//! (GeniusLocusKit/Tests/GeniusLocusKitTests/EncoderActivationTests.swift);
//! its storage-gone twin is `activation_with_storage_gone_registers_nothing`
//! in `encoder_activation_tests.rs`. Same fixture values and asserts.
//!
//! Also here: a read-preserving open of an estate with no active row (twin
//! of `frozenOpenWithNoActiveRowKeepsTheLaneOff`) and an open handle whose
//! registry read fails (twin of `unreadableRegistryKeepsTheLaneOff`). The
//! once-per-open rule for the lane-off set is the in-crate test
//! `encoder_lane_off_once_set_follows_the_open` (coordinator/tests/encoder_lane_off.rs), because the
//! set is crate-private.

mod no_active_row;
mod read_preserving_open;
mod support;
mod unreadable_registry;
