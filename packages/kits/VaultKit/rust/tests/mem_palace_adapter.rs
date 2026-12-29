// codechi:test zit
//! MemPalaceChromaAdapter tests that read no palace: the unit-program half.
//!
//! Timestamp normalization, the write-direction refusal, the shipping limit defaults, the
//! import budget's message and map_sql_error's message format. The fixture-palace conformance
//! tests, the missing-store error, the bridge import, the guarded live-palace import and the
//! import-bound tests that read a palace on disk are in the integration program's
//! `tests/integration/mem_palace_adapter.rs`.

use std::path::Path;

use vault_kit::mem_palace_chroma_adapter::canonical_iso8601_from_mem_palace;
use vault_kit::{MemPalaceChromaAdapter, VaultAdapter};

/// The fixture palace root, relative to the crate manifest.
const FIXTURE_PALACE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../Tests/VaultKitTests/Fixtures/mempalace"
);

// MARK: - Timestamp normalization

#[test]
fn canonical_iso8601_the_four_mem_palace_shapes_plus_rejections() {
    let f = canonical_iso8601_from_mem_palace;
    // Naive microseconds (filed_at) — truncate to milliseconds, UTC.
    assert_eq!(f("2026-05-08T04:27:12.542283").as_deref(), Some("2026-05-08T04:27:12.542Z"));
    // Explicit UTC offset (tunnel created_at).
    assert_eq!(
        f("2026-05-29T08:38:47.205501+00:00").as_deref(),
        Some("2026-05-29T08:38:47.205Z")
    );
    // SQLite CURRENT_TIMESTAMP (KG rows).
    assert_eq!(f("2026-04-28 02:48:07").as_deref(), Some("2026-04-28T02:48:07.000Z"));
    // Date-only (diary `date`).
    assert_eq!(f("2026-05-08").as_deref(), Some("2026-05-08T00:00:00.000Z"));
    // Short fraction pads; trailing Z accepted.
    assert_eq!(f("2026-05-08T04:27:12.5").as_deref(), Some("2026-05-08T04:27:12.500Z"));
    assert_eq!(f("2026-05-08T04:27:12.542Z").as_deref(), Some("2026-05-08T04:27:12.542Z"));
    // Non-UTC offsets are rejected (no tz arithmetic), as is garbage.
    assert_eq!(f("2026-05-08T04:27:12+02:00"), None);
    assert_eq!(f("2026-05-08T04:27:12-05:00"), None);
    assert_eq!(f("not a date"), None);
    assert_eq!(f("2026-05-08T04:27"), None);
    assert_eq!(f(""), None);
}

// MARK: - Read-only direction

#[test]
fn from_ir_is_rejected_mem_palace_is_a_source_never_a_destination() {
    let err = MemPalaceChromaAdapter::new()
        .from_ir(&[], Path::new(FIXTURE_PALACE))
        .expect_err("write direction must be rejected");
    assert!(matches!(err, vault_kit::VaultKitError::AdapterError(_)));
}

// MARK: - Import bounds (the palace root is untrusted input)
//
// Both ports assert the same limits, observed values, and default constants;
// divergent caps would mean an import that succeeds in one port and fails in the
// other. The tests that reject a palace on disk are in the integration program.

use vault_kit::mem_palace_chroma_adapter::{
    MemPalaceImportBudget, MemPalaceImportLimits, MAX_IMPORT_ROWS, MAX_MATERIALIZED_BYTES,
    MAX_SQLITE_VM_STEPS, MAX_TUNNELS_JSON_BYTES, SQLITE_PROGRESS_GRAIN,
};

#[test]
fn shipping_limit_defaults_are_the_documented_values_identical_to_swift() {
    // Asserted literally in both ports. Changing a default here must change the
    // other port's assertion in the same commit.
    let limits = MemPalaceImportLimits::default();
    assert_eq!(limits.max_tunnels_json_bytes, 67_108_864);
    assert_eq!(limits.max_import_rows, 20_000_000);
    assert_eq!(limits.max_materialized_bytes, 1_073_741_824);
    assert_eq!(limits.max_sqlite_vm_steps, 1_000_000_000);
    assert_eq!(limits.sqlite_progress_grain, 1_000_000);
    // The struct defaults and the public constants are one source of truth.
    assert_eq!(MAX_TUNNELS_JSON_BYTES, 67_108_864);
    assert_eq!(MAX_IMPORT_ROWS, 20_000_000);
    assert_eq!(MAX_MATERIALIZED_BYTES, 1_073_741_824);
    assert_eq!(MAX_SQLITE_VM_STEPS, 1_000_000_000);
    assert_eq!(SQLITE_PROGRESS_GRAIN, 1_000_000);
}

#[test]
fn budget_names_the_limit_and_the_observed_value_for_an_oversized_tunnels_file() {
    // The budget's own contract, independent of any palace on disk: the
    // message must carry BOTH numbers so an operator can act on it.
    let mut budget = MemPalaceImportBudget::new(MemPalaceImportLimits {
        max_tunnels_json_bytes: 100,
        ..MemPalaceImportLimits::default()
    });
    let err = budget
        .charge_tunnels_file(4096, std::path::Path::new("/tmp/tunnels.json"))
        .expect_err("must reject");
    let message = err.to_string();
    assert!(message.contains("4096"), "{message}");
    assert!(message.contains("100"), "{message}");
    assert!(message.contains("was not read"), "{message}");
}

/// Checks map_sql_error's `<context>: <diagnostic>` format, not any call site's label.
#[test]
fn map_sql_error_formats_step_and_query() {
    let budget = MemPalaceImportBudget::default();
    let error = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_NOTADB),
        Some("file is not a database".to_owned()),
    );
    let result = budget.map_sql_error("prepare segment lookup", error);
    let vault_kit::VaultKitError::AdapterError(msg) = result else {
        panic!("expected AdapterError, got {result:?}");
    };
    let prefix = "prepare segment lookup: ";
    assert!(msg.starts_with(prefix), "{msg}");
    assert!(!msg[prefix.len()..].is_empty(), "{msg}");
}
