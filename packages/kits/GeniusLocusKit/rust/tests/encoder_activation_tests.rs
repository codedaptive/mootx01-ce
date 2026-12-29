//! The `"encoder"` value of the `embedding_provider` manifest key and its
//! failure contract on the Rust coordinator: the default (nil) resolver and
//! a directory whose vocabulary hashes wrong both leave the estate with no
//! encoder and never panic or error out of `apply_provisioned_embedding_provider`;
//! plus the two companion manifest keys and their defaults.
//!
//! Failure modes: a factory error escaping the apply path, or a malformed
//! `encoder_head` value breaking the read instead of falling back.
//!
//! The seeding tests (`encoder_activation_seeds_the_default_encoder_row` and
//! `wire_glk_substores_seeds_through_the_open_path`) verify that upgrade
//! never creates content; seeding belongs to provision and
//! serve. `activate_span_encoder` at open (`seed_if_absent` true) seeds the
//! bundled row before reading the registry so an estate is encoder-active
//! from its first open. Twin of Swift
//! `EncoderActivationTests.provisionSeedsTheActiveEncoderRowAndActivatesUnderIt`
//! and `serveOpenPathSeedsThroughWireGLKSubstores`.
//!
//! `activation_with_storage_gone_registers_nothing`: activation on a handle
//! whose storage is gone asks the resolver for no model and registers no
//! encoder (no substitute encoder). Twin of Swift
//! `EncoderLaneOffTests.storageGoneRegistersNothing`; the rest of that suite
//! is `encoder_lane_off_tests.rs`.

mod glk_wiring;
mod manifest_keys;
mod seeding;
mod support;
