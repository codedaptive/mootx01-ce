//! JSONL loader for versioned CDL oracle vectors.
//!
//! Loads rows from Tests/ContextDistillLibTests/Vectors/ relative to
//! CARGO_MANIFEST_DIR. Each row is kept as serde_json::Value so the
//! conformance tests can compare fields directly without a Rust schema.
//!
//! This file is declared as `mod oracle_vectors;` in tests/main.rs and, by
//! `#[path]`, in tests/validation/main.rs. The support.rs files of the unit
//! program's atoms_conformance, and of the validation program's conformance,
//! atoms_conformance and selection_conformance, use it via `use crate::oracle_vectors;`.
//! The v23_attributed_conformance runner in tests/shared/v23_full_row.rs uses it in
//! both programs.
//! No #[test] functions live here.

use std::path::PathBuf;
use serde_json::Value;

/// Load all rows from one v22 bed file by name (e.g. "debug7", "sample30").
/// File path: ../Tests/ContextDistillLibTests/Vectors/{name}-intent-span-v22.jsonl
/// relative to CARGO_MANIFEST_DIR.
///
/// Used by atoms_conformance/support.rs and validation/{conformance, atoms_conformance,
/// selection_conformance}/support.rs.
pub fn load_bed(name: &str) -> Vec<Value> {
    load_bed_suffix(name, "intent-span-v22")
}

/// Load all rows from one bed file using an explicit converter suffix.
///
/// - `name`: bed name, e.g. "debug7", "sample30", "locomo".
/// - `suffix`: filename suffix that selects the converter, e.g.
///   "intent-span-v22" or "intent-span-v23-attributed".
///
/// File path: ../Tests/ContextDistillLibTests/Vectors/{name}-{suffix}.jsonl
/// relative to CARGO_MANIFEST_DIR.
pub fn load_bed_suffix(name: &str, suffix: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/ContextDistillLibTests/Vectors")
        .join(format!("{}-{}.jsonl", name, suffix));
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid JSON line"))
        .collect()
}
