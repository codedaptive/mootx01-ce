use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use harness::{all_primitives, find_primitive, hardware};

mod catalog_bench {
    pub(crate) mod git_commit;
    pub(crate) mod measure;
    pub(crate) mod measurement;
    pub(crate) mod platform;
    pub(crate) mod report;
    pub(crate) mod run_one;
    pub(crate) mod timing;
    pub(crate) mod usage;
}

use catalog_bench::git_commit::git_commit;
use catalog_bench::platform::Platform;
use catalog_bench::report::Report;
use catalog_bench::run_one::run_one;
use catalog_bench::timing::Timing;
use catalog_bench::usage::usage;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut vector_root: Option<PathBuf> = None;
    let mut primitive: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut quick = false;
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--vectors" => {
                i += 1;
                if i >= args.len() {
                    usage()
                };
                vector_root = Some(PathBuf::from(&args[i]));
            }
            "--primitive" => {
                i += 1;
                if i >= args.len() {
                    usage()
                };
                primitive = Some(args[i].clone());
            }
            "--out" => {
                i += 1;
                if i >= args.len() {
                    usage()
                };
                out = Some(PathBuf::from(&args[i]));
            }
            "--quick" => quick = true,
            "--help" | "-h" => usage(),
            _ => usage(),
        }
        i += 1;
    }
    let root = vector_root.unwrap_or_else(|| usage());
    let descriptors = if let Some(name) = primitive {
        vec![find_primitive(&name).unwrap_or_else(|| {
            eprintln!("unknown primitive: {name}");
            usage()
        })]
    } else {
        all_primitives()
    };
    let (warmup_ms, measure_ms) = if quick { (5, 20) } else { (30, 120) };
    let mut measurements = Vec::new();
    for desc in descriptors {
        let row = run_one(
            desc,
            &root,
            Duration::from_millis(warmup_ms),
            Duration::from_millis(measure_ms),
        )
        .unwrap_or_else(|error| {
            eprintln!("{}", error);
            std::process::exit(1);
        });
        println!(
            "  {:30} {:4} cases  {:10} ns/batch  {:10.1} ns/case",
            row.primitive, row.cases_per_iteration, row.ns_per_batch_min, row.ns_per_case_min
        );
        measurements.push(row);
    }
    let generated_at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let report = Report {
        schema_version: "catalog-1",
        language: "rust",
        op: "canonical_primitive_validation",
        date: generated_at[..10].into(),
        generated_at,
        hardware_tag: hardware::tag(),
        commit_sha: git_commit(),
        vector_root: root.display().to_string(),
        timing: Timing {
            warmup_ms,
            measure_ms,
            quick_mode: quick,
        },
        platform: Platform {
            arch: moot_math_speedtest::platform_arch().into(),
            os: env::consts::OS.into(),
        },
        measurements,
    };
    // Default: the dated folder under apps/moot-math-speedtest/results/. The
    // report date is UTC, the same date the folder name carries.
    let out = out.unwrap_or_else(|| {
        moot_math_speedtest::default_output_file(
            &report.date,
            &report.hardware_tag,
            "catalog-rust.json",
        )
    });
    let contents = serde_json::to_string_pretty(&report)? + "\n";
    let written = (|| {
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out, contents)
    })();
    if let Err(error) = written {
        eprintln!("catalog-bench: cannot write {}: {}", out.display(), error);
        std::process::exit(1);
    }
    println!("  wrote {}", out.display());
    Ok(())
}
