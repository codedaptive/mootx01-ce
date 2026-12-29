#[path = "../../../tests/integration/xlm_pin_fixture.rs"]
mod xlm_pin_fixture;
mod check_xlm_tokenizer_pin_tests;
mod col_large_live_tests;
mod col_small_live_tests;
mod col_support;
mod entry_test_support;
mod coreml_entry_cache_tests;
mod onnx_compiled_entry_tests;
mod onnx_compiled_entry_from_default_tests;
#[cfg(unix)]
mod coreml_entry_regular_file_tests;
mod refusal_clear_tests;
mod resident_base_ort_support;
mod resident_base_ort_tests;
#[cfg(target_os = "macos")]
mod refusal_drops_session_live_tests;

use model_runtime_kit::ModelPackageDescriptor;
use model_runtime_kit_providers::LLMLinguaOnnxBackendFactory;
use std::path::PathBuf;
use std::time::Instant;
