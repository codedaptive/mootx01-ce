// Each file in this directory is a module of this program; the shared scratch
// guard, fold fixtures and bounded-call fakes come in by #[path].

#[path = "../scratch/mod.rs"]
mod scratch;
#[path = "../support/wing_lexicon_fold.rs"]
mod support;
#[cfg(feature = "onnx")]
#[path = "../support/deadline_contract.rs"]
mod deadline_contract;
#[cfg(feature = "onnx")]
#[path = "../support/cosine.rs"]
mod cosine;
#[cfg(feature = "onnx")]
#[path = "../support/onnx_assets_root.rs"]
mod onnx_assets_root;
#[cfg(feature = "onnx")]
#[path = "../support/vem_fixture.rs"]
mod vem_fixture;
#[cfg(feature = "onnx")]
#[path = "../support/source.rs"]
mod source;
#[cfg(feature = "onnx")]
#[path = "../support/assert_norm_within_reference.rs"]
mod assert_norm_within_reference;

#[cfg(feature = "onnx")]
mod fall_back_watch_deadline;
#[cfg(feature = "onnx")]
mod onnx_arctic_s_span_cpu_live;
#[cfg(feature = "onnx")]
mod onnx_call_gate_deadline;
#[cfg(feature = "onnx")]
mod onnx_cem_three_plane_live;
#[cfg(feature = "onnx")]
mod onnx_dead_reason_seam;
#[cfg(feature = "onnx")]
mod onnx_graph_set_engine_rule;
#[cfg(feature = "onnx")]
mod onnx_minilm_provider_live;
#[cfg(feature = "onnx")]
mod onnx_minilm_span_factory_live;
#[cfg(feature = "onnx")]
mod onnx_vea_three_plane_live;
#[cfg(feature = "onnx")]
mod onnx_vem_minilm_mean_live;
mod p07_room_topic_store_tests;
mod pair_scorer_loader_for_tests;
mod scoped_lsa_matrix_budget_seam;
mod reclaim_estate_lsa_serving_read;
#[cfg(feature = "onnx")]
mod span_encoder_loader_for_live;
mod span_encoder_loader_for_tests;
mod wing_lexicon_fold_batch_sqlite;
mod wing_lexicon_fold_rollback;
mod wing_lexicon_sqlite_capture;
