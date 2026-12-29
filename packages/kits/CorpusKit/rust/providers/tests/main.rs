// The unit test executable for the crate (BUILD-REBUILD step 3, 2026-10-23; GeniusLocusKit's
// pattern). Every top-level file in this directory is a module of this program instead of its own
// executable; the group programs in integration/ and validation/ are separate (see Cargo.toml). A file that needs features carries them below as #[cfg(...)], exactly the
// required-features its own [[test]] had. Run one file's tests with a name filter:
// `CARGO_TEST_ARGS="<module>::"`. A new test file is added here as `mod <file>;`;
// autotests is off in the manifest, so a file that is not listed does not run.

mod scratch;

mod arctic_factory_proof;
mod basis_fixture;
mod child_encoder_fake_channel;
mod child_pair_scorer_tests;
mod child_span_encoder_tests;
mod deterministic_tokenizer_tests;
mod lsa_basis_serialization_tests;
mod lsa_seam_tests;
mod minilm_conformance_tests;
#[cfg(feature = "onnx")]
mod onnx_encoder_tests;
mod p06_wing_lexicon_tests;
mod pair_scorer_factory_tests;
mod random_indexing_tests;
mod ri_basis_serialization_tests;
mod ri_counts_decomposition_tests;
mod shadow_reclaim_guard_room_topic_tests;
mod shadow_reclaim_guard_scoped_lsa_tests;
mod span_encoder_factory_tests;
mod trainable_embedding_basis_tests;
mod wing_lexicon_declared_reads_tests;
#[cfg(feature = "test-seams")]
mod wing_lexicon_fold_batch_tests;
mod wordpiece_reference_tests;
