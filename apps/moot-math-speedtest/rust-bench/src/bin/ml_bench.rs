// src/bin/ml_bench.rs
//
// SubstrateML algorithm benchmark sweep. Measures per-(algorithm,
// size, params) latency for the 15 SubstrateML algorithms plus the
// GLK matrix_decayed_projection maintenance pass and the §8.3
// qid_adjacency BFS distance (17 total) — the
// cold-path / dreaming-daemon math — and emits structured JSON.
//
// Timing claims cite a measured ns/call with hardware, date and
// commit (METHODOLOGY.md).
//
// USAGE
//
//   ml-bench [--seed <0xhex>]
//            [--algorithm <name>]   (one of the 17 algorithms or `all`)
//            [--out <path>]          (.json file or directory)
//            [--quick]               (smaller sweep for iteration)

use std::env;
use std::path::PathBuf;
use std::process;

use harness::{hardware, SplitMix64};
use moot_math_speedtest::DEFAULT_SEED;

mod ml_bench {
    pub(crate) mod algorithm_groups;
    pub(crate) mod build_adjacency;
    pub(crate) mod chrono_date;
    pub(crate) mod make;
    pub(crate) mod measure_anomaly;
    pub(crate) mod measure_bradley_terry;
    pub(crate) mod measure_community_detection;
    pub(crate) mod measure_composite_distance;
    pub(crate) mod measure_eigenvalue_centrality;
    pub(crate) mod measure_feature_extractors;
    pub(crate) mod measure_fft;
    pub(crate) mod measure_float_simhash;
    pub(crate) mod measure_info_theory;
    pub(crate) mod measure_lattice_distance;
    pub(crate) mod measure_llm_calibration;
    pub(crate) mod measure_matrix_decayed_projection;
    pub(crate) mod measure_moment_summary;
    pub(crate) mod measure_nmf;
    pub(crate) mod measure_qid_adjacency;
    pub(crate) mod measure_random_walks;
    pub(crate) mod measure_temporal_compression;
    pub(crate) mod measurement;
    pub(crate) mod parse_seed;
    pub(crate) mod rand_f32_01;
    pub(crate) mod time_loop;
    pub(crate) mod timing_windows;
    pub(crate) mod usage;
    pub(crate) mod write_report;
}

use ml_bench::algorithm_groups::ALGORITHM_GROUPS;
use ml_bench::chrono_date::chrono_date;
use ml_bench::parse_seed::parse_seed;
use ml_bench::timing_windows::{MEASURE_FULL, MEASURE_QUICK, WARMUP_FULL, WARMUP_QUICK};
use ml_bench::usage::usage;
use ml_bench::write_report::write_report;

fn main() {
    let mut args = env::args().skip(1).peekable();
    let mut seed = DEFAULT_SEED;
    let mut algorithm: Option<String> = None;
    let mut out_arg: Option<PathBuf> = None;
    let mut quick = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => seed = parse_seed(&args.next().unwrap_or_else(|| usage())),
            "--algorithm" => algorithm = Some(args.next().unwrap_or_else(|| usage())),
            "--out" => out_arg = Some(PathBuf::from(args.next().unwrap_or_else(|| usage()))),
            "--quick" => quick = true,
            "--help" | "-h" => usage(),
            _ => {
                eprintln!("unknown arg: {}", arg);
                usage();
            }
        }
    }
    let want = algorithm.unwrap_or_else(|| "all".into());
    if want != "all" && !ALGORITHM_GROUPS.iter().any(|(name, _)| want == *name) {
        eprintln!("unknown algorithm: {}", want);
        usage();
    }
    let (warmup, measure) = if quick {
        (WARMUP_QUICK, MEASURE_QUICK)
    } else {
        (WARMUP_FULL, MEASURE_FULL)
    };
    println!(
        "ml-bench (Rust) seed=0x{:016x} algorithm={} {}",
        seed,
        want,
        if quick { "[quick]" } else { "" }
    );
    let mut all = Vec::new();
    let mut rng = SplitMix64::new(seed);
    let want_all = want == "all";
    for &(name, measure_algorithm) in &ALGORITHM_GROUPS {
        if want_all || want == name {
            let ms = measure_algorithm(&mut rng, warmup, measure);
            for m in &ms {
                println!(
                    "  {:32} {:40} min={:>10}ns iters={}",
                    m.algorithm, m.params, m.ns_per_call_min, m.iterations
                );
            }
            all.extend(ms);
        }
    }
    let out = match out_arg {
        Some(p) => {
            if p.is_dir() || p.extension().is_none() {
                p.join("substrate_ml-rust.json")
            } else {
                p
            }
        }
        None => {
            // Default: the dated folder under apps/moot-math-speedtest/results/.
            let out = moot_math_speedtest::default_output_file(
                &chrono_date(),
                &hardware::tag(),
                "substrate_ml-rust.json",
            );
            out
        }
    };
    if let Err(error) = write_report(&out, seed, quick, &all) {
        eprintln!("ml-bench: cannot write {}: {}", out.display(), error);
        process::exit(1);
    }
    println!();
    println!("  wrote {}", out.display());
}
