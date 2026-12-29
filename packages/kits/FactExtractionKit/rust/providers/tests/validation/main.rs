//! The crate's validation group (rule 11): each shipped ONNX judge package's
//! activation descriptor, then its accuracy at its cut, measured through this
//! kit's loader, judge and confidence floor against the figures the package
//! shipped with. It runs only with `MOOT_JUDGE_SHIP_DIR` (the folder holding
//! the package folders), `MOOT_JUDGE_TEST_SET` (the judge test set's
//! `test.jsonl`) and `ORT_DYLIB_PATH` set; with either judge variable unset or
//! empty it says so and skips. Run it with `make test-one
//! DIR=packages/kits/FactExtractionKit/rust-providers GROUP=validation
//! MOOT_JUDGE_SHIP_DIR=<folder> MOOT_JUDGE_TEST_SET=<file> ORT_DYLIB_PATH=<dylib>`
//! and either `CARGO_TEST_ARGS="judge_package_activation:: -- --nocapture"`
//! (the activation check only) or `CARGO_TEST_ARGS="int4_onnx -- --nocapture"`
//! (activation and the accuracy measurement, which takes hours);
//! `--nocapture` keeps the summary lines in the record. Every new file must be
//! declared below; `env_path`, `judge_candidate` and `non_empty_path` are the
//! shared helpers in `tests/support/`.

mod activation_check;
#[path = "../support/env_path.rs"]
mod env_path;
#[path = "../support/lab_folder.rs"]
mod lab_folder;
#[path = "../support/judge_candidate.rs"]
mod judge_candidate;
mod judge_package_accuracy;
mod judge_package_activation;
mod lab_record;
mod load_shipped_package;
mod measure_inputs;
mod measure_package;
mod measured_counts;
#[path = "../support/non_empty_path.rs"]
mod non_empty_path;
mod read_lab_record;
mod read_test_set;
mod reference_gate;
mod row_kept;
#[path = "../support/resident_generation_receipt.rs"]
mod resident_generation_receipt;
#[path = "../support/resident_output_object_refusal.rs"]
mod resident_output_object_refusal;
#[path = "../support/resident_run_receipts.rs"]
mod resident_run_receipts;
#[path = "../support/resident_run_receipts_write.rs"]
mod resident_run_receipts_write;
mod resident_generation_live;
mod resident_zero_generation_live;
mod run_resident_generation;
mod test_row;
