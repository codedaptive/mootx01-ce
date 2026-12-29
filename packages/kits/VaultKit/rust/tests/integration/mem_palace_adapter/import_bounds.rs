//! The import limits reject an oversized palace, naming the limit (the tunnels.json test also
//! names the observed size), and a raised tunnels limit reaches the JSON decode instead.

// MARK: - Import bounds (the palace root is untrusted input)
//
// Both ports assert the same limits and observed values (the default constants
// are asserted in the unit program). Both must reject the same fixture with an
// equivalent error; divergent caps would mean an import that succeeds in one port
// and fails in the other.

use vault_kit::mem_palace_chroma_adapter::MemPalaceImportLimits;
use super::support::{limit_error_message, temporary_palace_copy, FIXTURE_PALACE};
use vault_kit::{MemPalaceChromaAdapter, VaultAdapter};

#[test]
fn oversized_tunnels_json_is_rejected_before_the_file_is_read() {
    let root = temporary_palace_copy();
    // Deliberately MALFORMED as well as oversized. If the size check did not
    // precede the read, this would fail with the JSON decode error instead
    // of the limit. That is what
    // makes this a regression test for the unbounded read rather than a test
    // that some rejection happens.
    std::fs::write(root.path().join("tunnels.json"), "x".repeat(4096)).expect("write oversized tunnels");

    let adapter = MemPalaceChromaAdapter {
        limits: MemPalaceImportLimits {
            max_tunnels_json_bytes: 1024,
            ..MemPalaceImportLimits::default()
        },
        ..MemPalaceChromaAdapter::new()
    };
    let message = limit_error_message(adapter.to_ir(root.path()));

    assert!(message.contains("max_tunnels_json_bytes"), "{message}");
    assert!(message.contains("4096"), "must name the OBSERVED value: {message}");
    assert!(message.contains("1024"), "must name the LIMIT: {message}");
    // The proof the file was never parsed: no decode diagnostic.
    assert!(!message.contains("malformed"), "{message}");
}

#[test]
fn row_count_over_the_cap_is_rejected_naming_the_limit() {
    // The fixture's drawers scan alone returns more than three rows.
    let adapter = MemPalaceChromaAdapter {
        limits: MemPalaceImportLimits {
            max_import_rows: 3,
            ..MemPalaceImportLimits::default()
        },
        ..MemPalaceChromaAdapter::new()
    };
    let message = limit_error_message(adapter.to_ir(std::path::Path::new(FIXTURE_PALACE)));
    assert!(message.contains("max_import_rows"), "{message}");
    assert!(message.contains('3'), "must name the limit: {message}");
    assert!(message.contains("SQLite rows"), "{message}");
}

#[test]
fn materialized_byte_total_over_the_cap_is_rejected_naming_the_limit() {
    let adapter = MemPalaceChromaAdapter {
        limits: MemPalaceImportLimits {
            max_materialized_bytes: 16,
            ..MemPalaceImportLimits::default()
        },
        ..MemPalaceChromaAdapter::new()
    };
    let message = limit_error_message(adapter.to_ir(std::path::Path::new(FIXTURE_PALACE)));
    assert!(message.contains("max_materialized_bytes"), "{message}");
    assert!(message.contains("16"), "{message}");
}

#[test]
fn sqlite_progress_guard_abandons_a_query_past_the_step_budget() {
    // Grain 1 fires the handler every virtual-machine instruction, so a
    // one-step budget trips on the first statement rather than depending on
    // how much work the fixture happens to need.
    let adapter = MemPalaceChromaAdapter {
        limits: MemPalaceImportLimits {
            max_sqlite_vm_steps: 1,
            sqlite_progress_grain: 1,
            ..MemPalaceImportLimits::default()
        },
        ..MemPalaceChromaAdapter::new()
    };
    let message = limit_error_message(adapter.to_ir(std::path::Path::new(FIXTURE_PALACE)));
    assert!(message.contains("max_sqlite_vm_steps"), "{message}");
    // The named limit, not SQLite's bare "interrupted" diagnostic.
    assert!(message.contains("virtual-machine steps"), "{message}");
}

#[test]
fn raising_the_limit_above_the_file_restores_the_pre_fix_code_path() {
    // The runnable proof that the size check is what changes the outcome,
    // and therefore that the oversized test above is a real regression test.
    // With the cap raised ABOVE the same oversized-and-malformed file, the
    // read proceeds and the JSON decode fails. The test above
    // asserts that message is ABSENT; this one asserts it is present once
    // the bound is lifted. Same fixture, same file, opposite outcomes.
    let root = temporary_palace_copy();
    std::fs::write(root.path().join("tunnels.json"), "x".repeat(4096)).expect("write oversized tunnels");
    let adapter = MemPalaceChromaAdapter {
        limits: MemPalaceImportLimits {
            max_tunnels_json_bytes: 1_000_000,
            ..MemPalaceImportLimits::default()
        },
        ..MemPalaceChromaAdapter::new()
    };
    let message = limit_error_message(adapter.to_ir(root.path()));
    assert!(message.contains("malformed"), "{message}");
    assert!(!message.contains("max_tunnels_json_bytes"), "{message}");
}
