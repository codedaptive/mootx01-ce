//! Real-artifact proof for the registry-driven Arctic span encoder.
//!
//! Run only after the pinned ONNX reference has been produced:
//! `MOOT_ENCODER_PROOF=1 MOOT_ENCODER_MODEL_DIR=... MOOT_ENCODER_DATA_DIR=... \
//!  MOOT_ENCODER_REFERENCE_JSON=... MOOT_ENCODER_PROOF_OUTPUT=... \
//!  MOOT_ENCODER_TIMING_JSON=... \
//!  make test-one DIR=packages/kits/CorpusKit/rust-providers \
//!  CARGO_TEST_ARGS="--test main -- arctic_factory_proof:: --ignored"`

#![cfg(feature = "onnx")]

mod arctic_factory_matches_onnx_and_records_timing;
mod support;
