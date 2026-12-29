use observer_sink::{PersistenceStatsSink, StatsStore, StatsStoreSchema};
use intellectus_lib::{StatSample, StatsSink};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Create a temporary SQLite path for each test (unique per-test UUID in the name).
fn make_temp_path() -> String {
    let id = uuid::Uuid::new_v4();
    std::env::temp_dir()
        .join(format!("observer-sink-sink-{id}.sqlite"))
        .to_string_lossy()
        .to_string()
}

/// One metric sample at `ts`.
fn metric(ts: f64) -> StatSample {
    StatSample::Metric {
        name: "sink.refusal.metric".to_string(),
        value: 1.0,
        tags: HashMap::new(),
        ts,
    }
}

/// The sink case of OBSERVERSINK_SPEC §9 item 18. A sink over an unopened store drops
/// every sample, counts each refusal, and logs one line per refusal condition; a
/// successful flag read clears the latch, so the next condition (here, a closed store)
/// logs again.
#[test]
fn sink_surfaces_not_open_refusal_once() {
    let store = Arc::new(StatsStore::new(&make_temp_path()).expect("StatsStore::new"));
    let sink = PersistenceStatsSink::new(Arc::clone(&store), "sink-refusal".to_string());

    // Unopened: three samples, no panic, three refusals, one log line.
    for i in 0..3 {
        sink.receive(metric(1_700_000_000.0 + f64::from(i)));
    }
    assert_eq!(sink.not_open_refusals(), 3);
    assert_eq!(sink.not_open_refusal_logs(), 1);

    // Opened: the refused samples were never stored; the next one is.
    store.open().expect("open");
    assert_eq!(store.count_metrics().expect("count_metrics"), 0);
    sink.receive(metric(1_700_000_010.0));
    assert_eq!(store.count_metrics().expect("count_metrics"), 1);
    assert_eq!(sink.not_open_refusals(), 3);
    assert_eq!(sink.not_open_refusal_logs(), 1);

    // Closed: a new refusal condition after a successful flag read logs again.
    store.close().expect("close");
    sink.receive(metric(1_700_000_020.0));
    assert_eq!(sink.not_open_refusals(), 4);
    assert_eq!(sink.not_open_refusal_logs(), 2);
}

// MARK: - Logging on a broken stderr (SPEC §10 I-3)
//
// The sink's stderr lines must never panic the emitter. When stderr is a pipe whose
// reader has gone, a write fails with EPIPE (the Rust runtime ignores SIGPIPE, so the
// process is not killed), and a panicking print would unwind into the emitter. The
// parent test below runs `broken_stderr_child` in a fresh copy of this test program
// with its stderr on such a pipe: closing fd 2 inside this multi-threaded test
// process would break every other test's output, so the broken stderr lives only in
// the child process.

/// Names the case the child runs; absent outside the child, which then does nothing.
const BROKEN_STDERR_CASE_ENV: &str = "OBSERVER_SINK_BROKEN_STDERR_CASE";

/// Delete the store file and its WAL side files, best effort.
fn remove_store_files(path: &str) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(format!("{path}-wal"));
    let _ = std::fs::remove_file(format!("{path}-shm"));
}

/// Drop `table` through a second, raw connection to the store file at `path`, so
/// the store's next statement on it fails with an ordinary (transient-class)
/// storage error. The file is plain SQLite (no key), as in the seed-race raw tests.
fn drop_table_raw(path: &str, table: &str) {
    let conn = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("raw: SQLite initialisation was refused")
        .expect("raw: could not open DB");
    conn.execute_batch(&format!("DROP TABLE {table}"))
        .expect("raw: drop table");
}

/// The child half: runs only when `BROKEN_STDERR_CASE_ENV` names a case, inside
/// the process `sink_logging_never_panics_on_broken_stderr` starts. It waits on
/// stdin until the parent has dropped the read end of its stderr pipe, checks that
/// stderr writes now fail with `BrokenPipe`, then drives the sink down one logging
/// path. Any panic fails this test and so the child's exit status.
#[test]
fn broken_stderr_child() {
    use std::io::{Read, Write};

    let Ok(case) = std::env::var(BROKEN_STDERR_CASE_ENV) else {
        return;
    };

    // The default panic message goes to the broken stderr and is lost; report it on
    // stdout, which the parent reads, so a failure names its cause. This process
    // runs only this test, so the global hook touches no other test.
    std::panic::set_hook(Box::new(|info| println!("child panic: {info}")));

    // Barrier: the parent writes one byte only after it has dropped the reader.
    let mut go = [0u8; 1];
    std::io::stdin().read_exact(&mut go).expect("barrier byte from the parent");

    // Precondition: stderr really is a broken pipe in this process.
    let probe = std::io::stderr().write_all(b"probe\n");
    assert_eq!(
        probe.as_ref().map_err(std::io::Error::kind).err(),
        Some(std::io::ErrorKind::BrokenPipe),
        "stderr must be a pipe with no reader, got {probe:?}"
    );

    let path = make_temp_path();
    let store = Arc::new(StatsStore::new(&path).expect("StatsStore::new"));
    let sink = PersistenceStatsSink::new(Arc::clone(&store), "sink-broken-stderr".to_string());

    match case.as_str() {
        // The once-per-condition refusal line: an unopened store refuses the flag read.
        "refusal" => {
            sink.receive(metric(1_700_000_000.0));
            sink.receive(metric(1_700_000_001.0));
            assert_eq!(sink.not_open_refusals(), 2);
            assert_eq!(sink.not_open_refusal_logs(), 1);
        }
        // The per-sample flag-read line: the control table is gone.
        "flag_read" => {
            store.open().expect("open");
            drop_table_raw(&path, StatsStoreSchema::CONTROL_TABLE);
            let read = store.is_monitoring_enabled();
            assert!(
                matches!(&read, Err(e) if !StatsStore::is_not_open_refusal(e)),
                "flag read must fail with a non-refusal error, got {read:?}"
            );
            sink.receive(metric(1_700_000_000.0));
            assert_eq!(sink.not_open_refusals(), 0);
        }
        // The per-sample store-write line: the flag reads on, the metric table is gone.
        "store_write" => {
            store.open().expect("open");
            drop_table_raw(&path, StatsStoreSchema::METRIC_SAMPLES_TABLE);
            assert!(store.is_monitoring_enabled().expect("flag read"));
            let write = store.insert_metric(
                "sink.refusal.metric", 1.0, &BTreeMap::new(), 1_700_000_000.0, "probe",
            );
            assert!(
                matches!(&write, Err(e) if !StatsStore::is_not_open_refusal(e)),
                "insert must fail with a non-refusal error, got {write:?}"
            );
            sink.receive(metric(1_700_000_001.0));
            assert_eq!(sink.not_open_refusals(), 0);
        }
        other => panic!("unknown broken-stderr case {other:?}"),
    }

    store.close().expect("close");
    remove_store_files(&path);
}

/// Run `broken_stderr_child` for `case` in a fresh copy of this test program whose
/// stderr is a pipe the parent closes before the child logs. Returns whether the
/// child's single test passed, with its stdout for the failure message.
fn run_child_on_broken_stderr(case: &str) -> (bool, String) {
    use std::io::Write;
    use std::process::{Command, Stdio};

    // The harness names a test by its module path without the crate name.
    let module = module_path!();
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    let child_test = format!("{module}::broken_stderr_child");

    let exe = std::env::current_exe().expect("current_exe");
    let mut child = Command::new(exe)
        .args([child_test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(BROKEN_STDERR_CASE_ENV, case)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn the child test program");

    // Drop the only read end: from here every stderr write in the child is EPIPE.
    drop(child.stderr.take());
    // Release the barrier. A child that already exited makes this write fail; the
    // stdout check below reports that case, so the write's error is not needed.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(b"g");
    }

    let out = child.wait_with_output().expect("wait for the child test program");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    // "1 passed" proves the filter selected the child test and it ran to the end.
    let passed = out.status.success() && stdout.contains("test result: ok. 1 passed");
    (passed, format!("status {}; stdout:\n{stdout}", out.status))
}

/// I-3 on a broken stderr: each of the sink's three stderr lines (the not-open
/// refusal, the flag-read failure, the store-write failure) is written while stderr
/// is a pipe with no reader, and the sink must neither panic nor change its counts.
#[test]
fn sink_logging_never_panics_on_broken_stderr() {
    let mut failures = Vec::new();
    for case in ["refusal", "flag_read", "store_write"] {
        let (passed, detail) = run_child_on_broken_stderr(case);
        if !passed {
            failures.push(format!("case {case}: {detail}"));
        }
    }
    assert!(
        failures.is_empty(),
        "the sink panicked or failed on a broken stderr:\n{}",
        failures.join("\n")
    );
}
