// src/bin/topk_bench.rs
//
// Measures branchless top-K ladder maintenance (cookbook section 17.6).
// Sweeps K and N independently to characterize the SimdKernel
// hamming_top_k vs ScalarKernel hamming_top_k crossover and to
// check the cookbook section 17.1 hot-path budget of K=10 over
// 1M rows under 100 us.
//
// USAGE
//
//   topk-bench [--seed <0xhex>]
//              [--metric <name>]    (hamming | jaccard; default: hamming)
//              [--kernel <name>]    (default: all available; hamming only)
//              [--n <list>]         (default: 256,1024,4096,16384,
//                                    65536,262144,1048576)
//              [--k <list>]         (default: 1,4,10,32,100)
//              [--out <path>]
//              [--quick]
//
// METRIC jaccard (cookbook section 8.21): benches the production
// substrate_types::jaccard similarity in a brute-force top-K scan.
// There is no kernel Jaccard op — the product serves
// BinaryMetric::Jaccard from the brute-force engine only (MIH is
// Hamming-specific) — so the jaccard variant runs one scalar
// brute-force scan per (N, K) cell and reports kernel "scalar". Output op "jaccard_top_k",
// default file jaccard_topk-rust.json; same measurement fields as
// hamming_top_k so hamming-vs-jaccard scan cost is a field diff.
//
// OUTPUT
//
//   Structured JSON with per-(kernel, N, K) latency, written by default to
//   apps/moot-math-speedtest/results/{date}-{hw}/ (tracked).
//   Schema version "topk-1"; the `language` field
//   identifies the port.
//
// This file stays over 150 lines: the bin description above and `main`
// (about 120 lines of setup, the run banner and the two metric loops) pass the
// limit together, and shortening `main` needs a logic edit, which a file split
// does not make.

use std::fs;
use std::path::PathBuf;
use std::process;

use harness::SplitMix64;
use harness::{hardware, kernel_registry};
use moot_math_speedtest::{MEASURE_FULL, MEASURE_QUICK, WARMUP_FULL, WARMUP_QUICK};

use substrate_kernel::kernel::{KernelKind, PortableKernel};

mod topk_bench {
    pub(crate) mod args;
    pub(crate) mod fingerprint_from_rng;
    pub(crate) mod measure_jaccard_top_k;
    pub(crate) mod measure_top_k;
    pub(crate) mod parse_args;
    pub(crate) mod time_loop;
    pub(crate) mod today_date_utc;
    pub(crate) mod top_k_measurement;
    pub(crate) mod usage;
    pub(crate) mod write_json;
}

use topk_bench::measure_jaccard_top_k::measure_jaccard_top_k;
use topk_bench::measure_top_k::measure_top_k;
use topk_bench::parse_args::parse_args;
use topk_bench::today_date_utc::today_date_utc;
use topk_bench::top_k_measurement::TopKMeasurement;
use topk_bench::write_json::write_json;

fn main() {
    let args = parse_args();

    let kernels: Vec<KernelKind> = if let Some(k) = args.kernel {
        vec![k]
    } else {
        kernel_registry::available()
    };

    let (warmup, measure) = if args.quick {
        (WARMUP_QUICK, MEASURE_QUICK)
    } else {
        (WARMUP_FULL, MEASURE_FULL)
    };

    let out_path: PathBuf = if let Some(p) = args.out.as_deref() {
        PathBuf::from(p)
    } else {
        let dir = moot_math_speedtest::default_output_dir(&today_date_utc(), &hardware::tag());
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("failed to create output dir {}: {}", dir.display(), e);
            process::exit(1);
        }
        if args.metric == "jaccard" {
            dir.join("jaccard_topk-rust.json")
        } else {
            dir.join("hamming_topk-rust.json")
        }
    };

    eprintln!("# topk-bench (rust)");
    eprintln!("# seed:       0x{:016x}", args.seed);
    eprintln!("# hardware:   {}", hardware::tag());
    eprintln!(
        "# kernels:    {}",
        kernels
            .iter()
            .map(|k| k.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    eprintln!("# N values:   {:?}", args.n_list);
    eprintln!("# K values:   {:?}", args.k_list);
    eprintln!(
        "# timing:     warmup {}ms, measure {}ms{}",
        warmup.as_millis(),
        measure.as_millis(),
        if args.quick { " (quick)" } else { "" }
    );
    eprintln!();

    let mut all_measurements: Vec<TopKMeasurement> = Vec::new();
    if args.metric == "jaccard" {
        // One scalar scan per (N, K) cell: no kernel Jaccard op exists; the
        // product serves Jaccard from the brute-force engine only.
        eprintln!("  metric=jaccard (scalar brute-force scan)");
        let mut rng = SplitMix64::new(args.seed);
        for &n in &args.n_list {
            for &k_val in &args.k_list {
                let m = measure_jaccard_top_k(&mut rng, n, k_val, warmup, measure);
                eprintln!(
                    "    N={:>7}  K={:>4}  min: {:>9}ns  ({} iters)",
                    n, k_val, m.ns_min, m.iterations
                );
                all_measurements.push(m);
            }
        }
        eprintln!();
    }
    if args.metric == "hamming" {
        // Every kernel this loop runs times hamming_top_k, a Hamming-family op
        // (SPEC § 5 B-3), so the avx512 op rule that stress-test applies
        // (Op::is_hamming_family there) never skips a kernel here; only the
        // dispatcher check below can. The jaccard metric above dispatches no
        // kernel and labels its rows scalar, so it writes no avx512 cell.
    for k_kind in &kernels {
        let kernel = PortableKernel::of_kind(*k_kind);
        // If the dispatcher returned a different kind than requested
        // (e.g. simd-nightly feature disabled), skip rather than report
        // misleading numbers under the requested name.
        if kernel.kind() != *k_kind {
            eprintln!(
                "  skipping {} (dispatcher returned {})",
                k_kind.as_str(),
                kernel.kind().as_str()
            );
            continue;
        }
        eprintln!("  kernel={}", k_kind.as_str());
        let mut rng = SplitMix64::new(args.seed);
        for &n in &args.n_list {
            for &k_val in &args.k_list {
                let m = measure_top_k(&*kernel, &mut rng, n, k_val, warmup, measure);
                eprintln!(
                    "    N={:>7}  K={:>4}  min: {:>9}ns  ({} iters)",
                    n, k_val, m.ns_min, m.iterations
                );
                all_measurements.push(m);
            }
        }
        eprintln!();
    }
    }

    if let Err(e) = write_json(
        &all_measurements,
        &out_path,
        if args.metric == "jaccard" { "jaccard_top_k" } else { "hamming_top_k" },
        args.seed,
        warmup,
        measure,
        args.quick,
    ) {
        eprintln!("write failed: {}", e);
        process::exit(1);
    }
    eprintln!("  wrote {}", out_path.display());
}
