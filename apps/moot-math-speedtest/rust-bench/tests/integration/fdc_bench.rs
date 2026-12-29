//! fdc-bench child-process runs and the two library output tests on real
//! scratch files.

use std::fs;
use std::path::Path;

use crate::support::{
    assert_exit, assert_report_written, run_fdc, stderr_of, utf8, Scratch,
};

/// Each FDC child reconciles the scratch table, not the user's table. Without
/// run_fdc's LATTICE_POOL_DIR override, this fixture would remain untouched; a
/// red proof must point the inherited variable at a different scratch folder.
#[test]
fn fdc_bench_reconciles_only_the_scratch_lattice_table() {
    let tmp = Scratch::new("fdc_bench_reconciles_only_the_scratch_lattice_table");
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../../packages/libs/LatticeLib/Sources/LatticeLib/Resources/WordClassTable.json",
    );
    let mut table: serde_json::Value =
        serde_json::from_slice(&fs::read(bundled).expect("read bundled table"))
            .expect("parse bundled table");
    table["table_version"] = serde_json::json!("0.0.0-stale");
    fs::create_dir_all(tmp.join("lattice")).expect("create scratch lattice folder");
    let table_path = tmp.join("lattice/WordClassTable.json");
    fs::write(&table_path, serde_json::to_vec(&table).unwrap()).expect("write stale table");

    let out_file = tmp.join("f.json");
    let out = run_fdc(&tmp, &["--quick", "--out", utf8(&out_file)]);
    assert_exit(&out, 0);

    let quarantine = tmp.join("lattice/pool/quarantine");
    assert!(quarantine.is_dir(), "scratch quarantine was not created");
    assert!(
        fs::read_dir(&quarantine).unwrap().any(|entry| {
            let path = entry.unwrap().path();
            fs::read(path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .is_some_and(|value| value["table_version"] == "0.0.0-stale")
        }),
        "scratch quarantine did not contain the stale table"
    );
    let reseeded: serde_json::Value =
        serde_json::from_slice(&fs::read(&table_path).expect("read reseeded table"))
            .expect("parse reseeded table");
    assert_ne!(
        reseeded["table_version"].as_str().expect("reseeded table version"),
        "0.0.0-stale"
    );
}

/// The library creates missing output parents and writes the exact contents.
#[test]
fn fdc_bench_creates_missing_out_parent() {
    let tmp = Scratch::new("fdc_bench_creates_missing_out_parent");
    let out_file = tmp.join("a/b/f.json");
    moot_math_speedtest::write_output_file(&out_file, "{}\n").unwrap();
    assert_eq!(fs::read(&out_file).unwrap(), b"{}\n");
}

/// An unwritable output errors, and the diagnostic names the path and the error.
#[test]
fn fdc_bench_unwritable_out_message_names_path() {
    let tmp = Scratch::new("fdc_bench_unwritable_out_message_names_path");
    tmp.write_blocker();
    let out_file = tmp.join("blocker/f.json");
    let error = moot_math_speedtest::write_output_file(&out_file, "{}\n").unwrap_err();
    let message = moot_math_speedtest::cannot_write_message("fdc-bench", &out_file, &error);
    assert!(message.contains(utf8(&out_file)));
    assert_eq!(
        message,
        format!("fdc-bench: cannot write {}: {}", out_file.display(), error)
    );
}

/// An unwritable --out exits 1 with "fdc-bench: cannot write <path>: <reason>" on
/// stderr, not "FDC artifacts unavailable". The bundled artifacts are embedded with
/// include_bytes! in LatticeLib's fdc_runtime.rs, so that error would mean a broken
/// build, never a skip.
#[test]
fn fdc_bench_unwritable_out_exits_one() {
    let tmp = Scratch::new("fdc_bench_unwritable_out_exits_one");
    tmp.write_blocker();
    let out_file = tmp.join("blocker/f.json");
    let out = run_fdc(&tmp, &["--quick", "--out", utf8(&out_file)]);
    assert_exit(&out, 1);
    let err = stderr_of(&out);
    let prefix = format!("fdc-bench: cannot write {}: ", out_file.display());
    assert!(
        err.lines().filter_map(|line| line.strip_prefix(&prefix)).any(|reason| !reason.trim().is_empty()),
        "stderr must name the path and give a reason; stderr:\n{err}"
    );
    assert!(!err.contains("FDC artifacts unavailable"));
}

/// The report covers each shared workload in one ordered block, with its byte length.
#[test]
fn fdc_bench_report_names_exactly_the_shared_workloads() {
    let tmp = Scratch::new("fdc_bench_report_names_exactly_the_shared_workloads");
    let out_file = tmp.join("f.json");
    let out = run_fdc(&tmp, &["--quick", "--out", utf8(&out_file)]);
    assert_exit(&out, 0);
    assert_report_written(&out_file, &out);
    let report: serde_json::Value = serde_json::from_slice(&fs::read(&out_file).unwrap()).unwrap();
    let rows = report["measurements"].as_array().expect("measurements array");
    assert!(!rows.is_empty(), "measurements must not be empty");
    let workloads = moot_math_speedtest::fdc_workloads();
    let mut names = Vec::new();
    for row in rows {
        let name = row["workload"].as_str().expect("workload name");
        if names.last() != Some(&name) {
            names.push(name);
        }
        let (_, text) = workloads.iter().find(|(expected, _)| *expected == name)
            .unwrap_or_else(|| panic!("unknown workload {name}"));
        assert_eq!(row["bytes"], serde_json::json!(text.len()), "workload {name}");
    }
    assert_eq!(names, workloads.iter().map(|(name, _)| *name).collect::<Vec<_>>());
}
