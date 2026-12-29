//! The transfer coordinator, its routes, its job sidecar and the import file reads.
//!
//! Integration group: it reads seed files and writes transfer-jobs.json and export files in temporary directories.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod classify_import_file;
mod community_transfer_coordinator;
mod community_transfer_interrupted_job;
mod destination_exists;
mod detect_format;
mod export_directory;
mod export_execute;
mod export_plan;
mod import_execute;
mod job_status;
mod load_jobs;
mod save_jobs;
mod start_job;
mod support;
mod thread_job_runner;
mod transfer_dispatch;
