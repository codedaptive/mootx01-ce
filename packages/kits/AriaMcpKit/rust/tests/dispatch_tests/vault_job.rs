// codechi:test rit
//! moot_vault_job: tool schema and the job ledger's bounds and elapsed clock.

use aria_mcp::tool_list::build_tool_list;

// ---------------------------------------------------------------------------
// 10. Vault tools — backed by vault-kit
// ---------------------------------------------------------------------------
//
// The vault tools are backed by vault-kit. The tests under this section
// cover the `moot_vault_job` tool and its job ledger (the next block).

// ---------------------------------------------------------------------------
// moot_vault_job — FORCE tests
//
// The Rust backend is synchronous: vault ops complete before returning.
// These tests verify:
//   1. tools/list contains moot_vault_job with the shared wire schema.
//   2. VaultJobLedger bounds: after MAX_JOBS (100) jobs, oldest is evicted.
//      Verified by filling the ledger and confirming the first is gone.
//   3. VaultJobLedger elapsed time counts from the recorded start (from the
//      recording when no start was given) and reads zero below the start.
// ---------------------------------------------------------------------------

#[test]
fn vault_job_tool_in_list_with_swift_identical_schema() {
    // Gate: moot_vault_job is advertised in tools/list with the correct schema.
    // The schema is a wire contract both ports serve; it must match exactly:
    //   required: ["job_id"]
    //   job_id description: "Job ID returned by moot_vault_import or moot_vault_export."
    let tools = build_tool_list();
    let arr = tools.as_array().expect("build_tool_list must return array");
    let job_tool = arr
        .iter()
        .find(|t| t["name"].as_str() == Some("moot_vault_job"))
        .expect("moot_vault_job must be in tools/list");

    // required field must be ["job_id"]
    let required = job_tool["inputSchema"]["required"]
        .as_array()
        .expect("moot_vault_job schema must have required");
    assert_eq!(
        required,
        &[serde_json::json!("job_id")],
        "moot_vault_job required must be [\"job_id\"]; got: {required:?}"
    );

    // job_id property description is part of the wire contract.
    let desc = job_tool["inputSchema"]["properties"]["job_id"]["description"]
        .as_str()
        .unwrap_or("");
    assert!(
        desc.contains("Job ID returned by moot_vault_import or moot_vault_export"),
        "job_id description must match Swift; got: {desc}"
    );

    // description must reference running, complete and failed.
    let tool_desc = job_tool["description"].as_str().unwrap_or("");
    assert!(
        tool_desc.contains("running") && tool_desc.contains("complete") && tool_desc.contains("failed"),
        "moot_vault_job description must mention running/complete/failed; got: {tool_desc}"
    );
}

#[test]
fn vault_job_ledger_bounds_evict_oldest_entry() {
    // After MAX_JOBS (100) entries, inserting a 101st evicts the oldest.
    // The first-inserted job_id must no longer be findable; the 101st must.
    use aria_mcp::vault_tools::{
        VaultJobKind, VaultJobLedger, VaultJobRecord, VaultJobResult, ExportJobResult,
    };

    let ledger = VaultJobLedger::new();
    let first_id = "first-job-id".to_string();

    // Record 100 jobs (fills the ledger to capacity).
    for i in 0..100 {
        ledger.record(VaultJobRecord {
            job_id: if i == 0 { first_id.clone() } else { format!("job-{i}") },
            kind: VaultJobKind::Export,
            vault_path: "/tmp/test".to_string(),
            result: VaultJobResult::Exported(ExportJobResult {
                note_count: i,
                exported_at: "2026-06-12T00:00:00Z".to_string(),
            }),
        });
    }
    // First job must still be present at exactly capacity.
    assert!(
        ledger.get(&first_id).is_some(),
        "first job must be present at capacity"
    );

    // Push one more entry (101st) — oldest must be evicted.
    ledger.record(VaultJobRecord {
        job_id: "one-hundred-and-first".to_string(),
        kind: VaultJobKind::Export,
        vault_path: "/tmp/test".to_string(),
        result: VaultJobResult::Exported(ExportJobResult {
            note_count: 100,
            exported_at: "2026-06-12T00:00:01Z".to_string(),
        }),
    });

    assert!(
        ledger.get(&first_id).is_none(),
        "first job must be evicted after 101 entries"
    );
    assert!(
        ledger.get("one-hundred-and-first").is_some(),
        "101st job must be present in the ledger"
    );
}

#[test]
fn vault_job_ledger_elapsed_counts_from_start_at_each_poll() {
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
    use aria_mcp::vault_tools::{
        ExportJobResult, VaultJobClock, VaultJobKind, VaultJobLedger, VaultJobRecord, VaultJobResult,
    };

    let now = Arc::new(AtomicU64::new(1_000));
    let clock: VaultJobClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let ledger = VaultJobLedger::with_clock(clock);
    let job_id = uuid::Uuid::new_v4();
    let started = ledger.start();
    now.store(1_250, Ordering::SeqCst);
    ledger.record_started(VaultJobRecord {
        job_id: job_id.to_string(),
        kind: VaultJobKind::Export,
        vault_path: "/tmp/test".to_string(),
        result: VaultJobResult::Exported(ExportJobResult {
            note_count: 0,
            exported_at: "2026-06-12T00:00:00Z".to_string(),
        }),
    }, started);
    assert_eq!(ledger.snapshot(job_id).unwrap().elapsed_millis, 250);
    now.store(4_000, Ordering::SeqCst);
    assert_eq!(ledger.snapshot(job_id).unwrap().elapsed_millis, 3_000);
}

#[test]
fn vault_job_ledger_elapsed_counts_from_start_not_from_recording() {
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
    use aria_mcp::vault_tools::{
        ExportJobResult, VaultJobClock, VaultJobKind, VaultJobLedger, VaultJobRecord, VaultJobResult,
    };

    let now = Arc::new(AtomicU64::new(1_000));
    let clock: VaultJobClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let ledger = VaultJobLedger::with_clock(clock);
    let job_id = uuid::Uuid::new_v4();
    let started = ledger.start();
    now.store(1_200, Ordering::SeqCst);
    ledger.record_started(VaultJobRecord {
        job_id: job_id.to_string(),
        kind: VaultJobKind::Export,
        vault_path: "/tmp/test".to_string(),
        result: VaultJobResult::Exported(ExportJobResult {
            note_count: 0,
            exported_at: "2026-06-12T00:00:00Z".to_string(),
        }),
    }, started);
    now.store(1_500, Ordering::SeqCst);
    assert_eq!(ledger.snapshot(job_id).unwrap().elapsed_millis, 500);
}

#[test]
fn vault_job_ledger_elapsed_is_zero_when_clock_reads_below_start() {
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
    use aria_mcp::vault_tools::{
        ExportJobResult, VaultJobClock, VaultJobKind, VaultJobLedger, VaultJobRecord, VaultJobResult,
    };

    let now = Arc::new(AtomicU64::new(5_000));
    let clock: VaultJobClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let ledger = VaultJobLedger::with_clock(clock);
    let job_id = uuid::Uuid::new_v4();
    let started = ledger.start();
    ledger.record_started(VaultJobRecord {
        job_id: job_id.to_string(),
        kind: VaultJobKind::Export,
        vault_path: "/tmp/test".to_string(),
        result: VaultJobResult::Exported(ExportJobResult {
            note_count: 0,
            exported_at: "2026-06-12T00:00:00Z".to_string(),
        }),
    }, started);
    now.store(4_000, Ordering::SeqCst);
    assert_eq!(ledger.snapshot(job_id).unwrap().elapsed_millis, 0);
}

#[test]
fn vault_job_ledger_record_without_start_counts_from_recording() {
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
    use aria_mcp::vault_tools::{
        ExportJobResult, VaultJobClock, VaultJobKind, VaultJobLedger, VaultJobRecord, VaultJobResult,
    };

    let now = Arc::new(AtomicU64::new(2_000));
    let clock: VaultJobClock = {
        let now = now.clone();
        Arc::new(move || now.load(Ordering::SeqCst))
    };
    let ledger = VaultJobLedger::with_clock(clock);
    let job_id = uuid::Uuid::new_v4();
    ledger.record(VaultJobRecord {
        job_id: job_id.to_string(),
        kind: VaultJobKind::Export,
        vault_path: "/tmp/test".to_string(),
        result: VaultJobResult::Exported(ExportJobResult {
            note_count: 0,
            exported_at: "2026-06-12T00:00:00Z".to_string(),
        }),
    });
    now.store(2_300, Ordering::SeqCst);
    assert_eq!(ledger.snapshot(job_id).unwrap().elapsed_millis, 300);
}
