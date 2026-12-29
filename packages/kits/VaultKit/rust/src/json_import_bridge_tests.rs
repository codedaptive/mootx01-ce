//! Unit tests for the JSON import lane, one file per behaviour under
//! `json_import_bridge_tests/`, sharing `support.rs` and `support_determinism.rs`.
//! Each child names its `#[path]`: this file is itself loaded through `#[path]`.

#[path = "json_import_bridge_tests/support.rs"]
mod support;
#[path = "json_import_bridge_tests/support_determinism.rs"]
mod support_determinism;

#[path = "json_import_bridge_tests/parse_top_level.rs"]
mod parse_top_level;
#[path = "json_import_bridge_tests/parse_records.rs"]
mod parse_records;
#[path = "json_import_bridge_tests/parse_facts_tunnels_limits.rs"]
mod parse_facts_tunnels_limits;
#[path = "json_import_bridge_tests/resume_check_and_frames.rs"]
mod resume_check_and_frames;
#[path = "json_import_bridge_tests/import_pipeline.rs"]
mod import_pipeline;
#[path = "json_import_bridge_tests/receipt.rs"]
mod receipt;
#[path = "json_import_bridge_tests/determinism.rs"]
mod determinism;
#[path = "json_import_bridge_tests/subject_parse.rs"]
mod subject_parse;
#[path = "json_import_bridge_tests/subject_report.rs"]
mod subject_report;
#[path = "json_import_bridge_tests/capture_date.rs"]
mod capture_date;
#[path = "json_import_bridge_tests/resumable_import.rs"]
mod resumable_import;
