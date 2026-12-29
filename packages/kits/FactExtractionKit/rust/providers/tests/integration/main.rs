mod arctic_onnx_member_parity;
mod onnx_arctic_member;
mod onnx_arctic_selector;
mod arctic_onnx_selector_parity;
mod load_onnx_gliclass_member;
mod onnx_gliclass_backend_factory;
mod gliclass_onnx_member_parity;
#[cfg(unix)]
mod gliclass_onnx_finder_package;
#[cfg(unix)]
mod gliclass_onnx_package_fixture;
#[path = "../support/single_length_reference.rs"]
mod single_length_reference;
#[path = "../support/assert_model_pin.rs"]
mod assert_model_pin;
mod cross_encoder_judge_integration;
mod cross_encoder_judge_rc;
mod cross_encoder_judge_vitisai_npu;
mod cross_encoder_judge_v2_onnx;
#[path = "../support/onnx_judge_fixture.rs"]
mod onnx_judge_fixture;
#[path = "../support/env_path.rs"]
mod env_path;
#[path = "../support/lab_folder.rs"]
mod lab_folder;
mod fact_extraction_host_registration;
mod fact_judge_package_rules;
#[path = "../support/gliclass_host_fixture.rs"]
mod gliclass_host_fixture;
mod fact_finder_package_integration;
#[path = "../support/onnx_member_keys.rs"]
mod onnx_member_keys;
mod fact_finder_package_span_budget;
mod gliclass_member_manifest_integration;
mod gliclass_selector_integration;
#[path = "../support/gliclass_selector_fixture.rs"]
mod gliclass_selector_fixture;
mod fact_judge_admission_receipt;
mod fact_judge_runtime_integration;
#[cfg(unix)]
mod model_judge_receipt_charge;
mod fact_judge_start_chip_integration;
mod finder_loop_replay;
mod finder_loop_vector_integration;
#[cfg(unix)]
mod tiny_extraction_client;
#[cfg(unix)]
#[path = "../support/tiny_child.rs"]
mod tiny_child;
#[path = "../support/judge_candidate.rs"]
mod judge_candidate;
#[path = "../support/non_empty_path.rs"]
mod non_empty_path;
#[path = "../support/parity_decision.rs"]
mod parity_decision;
#[path = "../support/receipt_parity.rs"]
mod receipt_parity;
mod onnx_cross_encoder_load_missing_model;
mod onnx_tiny_live;
mod lora_template_adapter_loader_tests;
#[cfg(unix)]
mod onnx_tiny_live_peak;
#[path = "../support/onnx_tiny_reference.rs"]
mod onnx_tiny_reference;
#[path = "../support/npz.rs"]
mod npz;
mod resident_base_load_file_tests;
mod nuextract_qwen_full_file;
#[path = "../support/resident_generation_receipt.rs"]
mod resident_generation_receipt;
#[path = "../support/resident_generation_record.rs"]
mod resident_generation_record;
#[path = "../support/resident_run_receipts.rs"]
mod resident_run_receipts;
#[path = "../support/resident_run_receipts_write.rs"]
mod resident_run_receipts_write;
