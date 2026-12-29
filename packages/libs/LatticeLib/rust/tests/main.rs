// One integration-test program for the crate. Keeping each test file as a module
// relinks the kit stack once rather than once per file. With autotests disabled,
// every integration-test file must be listed here to run. Process-global table
// and cache users coordinate through serial; independent tests stay parallel.

mod serial;

mod code_test;
mod fdc_artifact_test;
mod fdc_code_language_test;
mod fdc_conformance_test;
mod fdc_interning_golden_test;
mod fdc_no_record_test;
mod fdc_semantic_conformance_test;
mod lattice_conformance_test;
mod live_table_swap_test;
mod no_record_accumulation_test;
mod novel_token_effectiveness_test;
mod novel_token_tagger_choice_test;
mod p10_lattice_scoring_tests;
mod pool_directory_pin_test;
mod pool_file_name_test;
mod pool_reducer_conflict_tests;
mod pool_submitter_path_guard_test;
mod text_primitives_test;
mod word_class_contract_test;
mod word_class_seed_test;
mod word_class_table_path_guard_test;
mod word_class_version_reconcile_test;
