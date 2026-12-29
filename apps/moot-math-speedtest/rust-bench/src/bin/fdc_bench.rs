use std::env;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use harness::hardware;
use lattice_lib::{Fdc, FdcContentKind};

mod fdc_bench {
    pub(crate) mod git_commit;
    pub(crate) mod measurement;
    pub(crate) mod report;
    pub(crate) mod timed;
    pub(crate) mod timing;
    pub(crate) mod usage;
}

use fdc_bench::git_commit::git_commit;
use fdc_bench::measurement::Measurement;
use fdc_bench::report::Report;
use fdc_bench::timed::timed;
use fdc_bench::timing::Timing;
use fdc_bench::usage::usage;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut quick = false;
    let mut out: Option<PathBuf> = None;
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--quick" => quick = true,
            "--out" => {
                i += 1;
                if i >= args.len() {
                    usage()
                };
                out = Some(PathBuf::from(&args[i]));
            }
            "--help" | "-h" => usage(),
            _ => usage(),
        };
        i += 1;
    }
    let workloads = moot_math_speedtest::fdc_workloads();
    let cold = Instant::now();
    black_box(Fdc::encode(&workloads[0].1));
    let cold_start_ns = cold.elapsed().as_nanos();
    if !Fdc::is_available() {
        return Err("FDC artifacts unavailable".into());
    }
    let (warmup_ms, measure_ms) = if quick { (5, 20) } else { (30, 120) };
    let warm = Duration::from_millis(warmup_ms);
    let window = Duration::from_millis(measure_ms);
    let mut rows = Vec::new();
    for (name, text) in &workloads {
        let is_code = *name == "code";
        let mut operations: Vec<(&str, Box<dyn FnMut() -> usize>)> = vec![
            (
                "encode",
                Box::new(|| Fdc::encode(text).map(|x| x.len()).unwrap_or(0)),
            ),
            (
                "encode_anchor_no_record",
                Box::new(|| {
                    let kind = if is_code {
                        FdcContentKind::Code
                    } else {
                        FdcContentKind::Text
                    };
                    let x = Fdc::encode_anchor_for_content_no_record(text, kind);
                    x.0.map(|s| s.len()).unwrap_or(0) ^ x.1.map(|s| s.len()).unwrap_or(0)
                }),
            ),
            (
                "semantic_candidates_8",
                Box::new(|| {
                    Fdc::semantic_candidates(text, 8)
                        .iter()
                        .fold(0usize, |a, c| a ^ c.code.len() ^ c.score as usize)
                }),
            ),
            (
                "semantic_decision",
                Box::new(|| {
                    Fdc::semantic_decision(text)
                        .map(|d| d.code.len() ^ d.score as usize)
                        .unwrap_or(0)
                }),
            ),
        ];
        for (operation, body) in operations.iter_mut() {
            let t = timed(warm, window, body);
            rows.push(Measurement {
                operation: (*operation).into(),
                workload: (*name).into(),
                bytes: text.len(),
                tokens: text.split_whitespace().count(),
                iterations: t.0,
                ns_per_call_min: t.1,
                ns_per_call_mean: t.2,
                ns_per_call_stddev: t.3,
            });
            println!("  {operation} {name}: {} ns", t.1);
        }
    }
    let generated_at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let report = Report {
        schema_version: "fdc-1",
        language: "rust",
        op: "fdc_classifier_v4",
        date: generated_at[..10].into(),
        generated_at,
        hardware_tag: hardware::tag(),
        commit_sha: git_commit(),
        classifier_version: Fdc::CLASSIFIER_VERSION.into(),
        data_version: Fdc::data_version().into(),
        semantic_model_version: Fdc::semantic_model_version().into(),
        semantic_model_sha256: Fdc::semantic_model_sha256().into(),
        cold_start_ns,
        timing: Timing {
            warmup_ms,
            measure_ms,
        },
        quick_mode: quick,
        measurements: rows,
    };
    // Default: the dated folder under apps/moot-math-speedtest/results/. The
    // report date is UTC, the same date the folder name carries.
    let out = out.unwrap_or_else(|| {
        moot_math_speedtest::default_output_file(
            &report.date,
            &report.hardware_tag,
            "fdc-rust.json",
        )
    });
    let contents = serde_json::to_string_pretty(&report)? + "\n";
    if let Err(failure) = moot_math_speedtest::write_report(
        "fdc-bench",
        &out,
        &contents,
        moot_math_speedtest::write_output_file,
    ) {
        eprintln!("{}", failure.message);
        std::process::exit(failure.exit_code);
    }
    println!("  wrote {}", out.display());
    Ok(())
}
