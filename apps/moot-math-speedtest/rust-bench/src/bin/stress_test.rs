// src/bin/stress_test.rs
//
// Empirical kernel benchmark sweep. Measures per-(kernel, op,
// batch_size, mode) latency and emits structured JSON for the
// kernel-learned-dispatch decision protocol.
//
// USAGE
//
//   stress-test [--seed <0xhex>]
//               [--op <name>]            (one of: hamming, simhash, or_reduce,
//                                          all; default: all)
//               [--kernel <name> | --all]  (default: --all)
//               [--out <path>]            (a directory; the binary chooses
//                                          the filename, or a single .json
//                                          path; default:
//                                          apps/moot-math-speedtest/results/
//                                          {date}-{hw}/)
//               [--quick]                 (faster, less stable; for iteration)
//
// MODES
//
//   batched     - the trait's batched method (default impl is a
//                 loop over the pair-at-a-time op; overrides exist
//                 in SimdKernel, in the substrate-kernel crate, behind
//                 its simd-nightly feature gate)
//   sequential  - explicit N-call loop of the pair-at-a-time op
//                 from the caller side, no batched method
//
// With the Scalar kernel the two modes do essentially identical
// work, so the gap measures trait dispatch and parameter-passing
// overhead. Backends that override the batched methods widen it.
//
// KERNEL HONESTY (SPEC § 5 B-3)
//
//   A requested kernel writes no cell for an op, and stderr gets one
//   indented skip line for it, when the dispatcher returns a different
//   kind, or when the kernel is avx512 and the op is outside the
//   Hamming family (only `hamming` is in it; see Op::is_hamming_family).
//
// OUTPUT
//
//   JSON file written to
//     apps/moot-math-speedtest/results/{YYYY-MM-DD}-{hw-slug}/
//       {op}-rust.json
//
//   The results folder is tracked; a bare run leaves new files in git status.
//   Decision docs cite the date + hardware tag + commit
//   hash that produced the numbers they quote.
//
// This file stays over 150 lines: `main` alone is about 200 lines (argument
// parsing, the run banner and the per-op, per-kernel loop), and shortening it
// needs a logic edit, which a file split does not make.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use harness::SplitMix64;
use harness::{hardware, kernel_registry};
use moot_math_speedtest::{DEFAULT_SEED, MEASURE_FULL, MEASURE_QUICK, WARMUP_FULL, WARMUP_QUICK};

use substrate_kernel::kernel::{KernelKind, PortableKernel};

mod stress_test {
    pub(crate) mod batch_sizes;
    pub(crate) mod expand_seed_to_32;
    pub(crate) mod fingerprint_from_rng;
    pub(crate) mod measure_hamming;
    pub(crate) mod measure_one_op;
    pub(crate) mod measure_or_reduce;
    pub(crate) mod measure_simhash;
    pub(crate) mod measurement;
    pub(crate) mod mode;
    pub(crate) mod mode_impl;
    pub(crate) mod op;
    pub(crate) mod op_impl;
    pub(crate) mod parse_seed;
    pub(crate) mod time_loop;
    pub(crate) mod usage;
    pub(crate) mod write_json;
}

use stress_test::batch_sizes::BATCH_SIZES;
use stress_test::measure_one_op::measure_one_op;
use stress_test::measurement::Measurement;
use stress_test::op::Op;
use stress_test::parse_seed::parse_seed;
use stress_test::usage::usage;
use stress_test::write_json::write_json;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut seed = DEFAULT_SEED;
    let mut out_arg: Option<String> = None;
    let mut kernel_arg: Option<String> = None;
    let mut all_kernels = false;
    let mut op_arg: String = "all".to_string();
    let mut quick = false;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                seed = parse_seed(&args[i]);
            }
            "--op" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                op_arg = args[i].clone();
            }
            "--kernel" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                kernel_arg = Some(args[i].clone());
            }
            "--all" => {
                all_kernels = true;
            }
            "--out" => {
                i += 1;
                if i >= args.len() {
                    usage();
                }
                out_arg = Some(args[i].clone());
            }
            "--quick" => {
                quick = true;
            }
            "--help" | "-h" => usage(),
            _ => usage(),
        }
        i += 1;
    }

    let ops: Vec<Op> = if op_arg == "all" {
        vec![
            Op::HammingDistanceBatch,
            Op::SimhashBlockBatch,
            Op::OrReduceBatch,
        ]
    } else {
        match Op::parse_cli(&op_arg) {
            Some(o) => vec![o],
            None => {
                eprintln!("unknown op: {op_arg}");
                process::exit(2);
            }
        }
    };

    let kernels: Vec<KernelKind> = match (kernel_arg, all_kernels) {
        (Some(_), true) => {
            eprintln!("--kernel and --all are mutually exclusive");
            process::exit(2);
        }
        (Some(name), false) => {
            let k = KernelKind::parse(&name).unwrap_or_else(|| {
                eprintln!("unknown kernel: {name}");
                process::exit(2);
            });
            vec![k]
        }
        (None, _) => kernel_registry::available(),
    };

    // Default per-(kernel, op, batch_size, mode) budget. The full sweep is
    // BATCH_SIZES.len() * 3 ops * 2 modes * N kernels cells, and each cell
    // needs warmup + measure, so total wall time is about
    // 9 * 3 * 2 * N * (WARMUP + MEASURE). For N=2, WARMUP=50ms and
    // MEASURE=200ms, that's 27 seconds. Each kernel adds the same cost, so the
    // total grows linearly with the kernel count.
    let (warmup, measure) = if quick {
        (WARMUP_QUICK, MEASURE_QUICK)
    } else {
        (WARMUP_FULL, MEASURE_FULL)
    };

    let out_dir = match out_arg.as_deref() {
        Some(p) => {
            let pb = PathBuf::from(p);
            // A .json path is one single-file destination, so it is only
            // valid when exactly one op runs.
            if pb.extension().map(|e| e == "json").unwrap_or(false) && ops.len() != 1 {
                eprintln!("--out <file.json> requires --op <one-op>");
                process::exit(2);
            }
            pb
        }
        None => moot_math_speedtest::default_output_dir(
            &chrono::Utc::now().format("%Y-%m-%d").to_string(),
            &hardware::tag(),
        ),
    };

    eprintln!("# stress-test (rust)");
    eprintln!("# seed:          0x{:016x}", seed);
    eprintln!("# hardware:      {}", hardware::tag());
    eprintln!(
        "# kernels:       {}",
        kernels
            .iter()
            .map(|k| k.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    eprintln!(
        "# ops:           {}",
        ops.iter()
            .map(|o| o.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    eprintln!("# batch sizes:   {:?}", BATCH_SIZES);
    eprintln!(
        "# timing:        warmup {}ms, measure {}ms{}",
        warmup.as_millis(),
        measure.as_millis(),
        if quick { " (quick)" } else { "" }
    );
    eprintln!();

    for op in &ops {
        let mut all_measurements: Vec<Measurement> = Vec::new();

        for &k in &kernels {
            // B-3, op rule: the avx512 kernel accelerates only the Hamming
            // family, and kind() takes no op argument, so the kind check
            // below cannot see that a simhash or or_reduce cell would time
            // scalar code under the avx512 label. This check runs first so
            // the skip names that reason on every host, including the hosts
            // where of_kind(Avx512) returns scalar and the kind check would
            // also skip the kernel, for a reason that is true but not the
            // one that applies to the op.
            if k == KernelKind::Avx512 && !op.is_hamming_family() {
                eprintln!(
                    "  skipping {} for {} (the {} kernel accelerates only Hamming ops; \
                     this op would time scalar code)",
                    k.as_str(),
                    op.cli_name(),
                    k.as_str()
                );
                continue;
            }
            let kernel = PortableKernel::of_kind(k);
            // B-3, kind rule: if the dispatcher returns a different kind
            // (simd without the simd-nightly feature, neon and avx2 with no
            // Rust kernel, avx512 off x86_64 or on a CPU without avx512f and
            // avx512vpopcntdq), skip this kernel rather than reporting the
            // returned kernel's numbers under the requested name.
            if kernel.kind() != k {
                eprintln!(
                    "  skipping {} ({} requested but dispatcher returned {})",
                    k.as_str(),
                    k.as_str(),
                    kernel.kind().as_str()
                );
                continue;
            }
            eprintln!("  kernel={}  op={}", k.as_str(), op.as_str());
            let mut rng = SplitMix64::new(seed);
            let ms = measure_one_op(*op, &*kernel, &mut rng, warmup, measure);
            all_measurements.extend(ms);
        }

        let file_path: PathBuf = if out_dir.extension().map(|e| e == "json").unwrap_or(false) {
            out_dir.clone()
        } else {
            if let Err(e) = fs::create_dir_all(&out_dir) {
                eprintln!("failed to create output dir {}: {}", out_dir.display(), e);
                process::exit(1);
            }
            out_dir.join(format!("{}-rust.json", op.cli_name()))
        };

        if let Err(e) = write_json(
            &all_measurements,
            &file_path,
            *op,
            seed,
            warmup,
            measure,
            quick,
        ) {
            eprintln!("write failed: {}", e);
            process::exit(1);
        }
        eprintln!("  wrote {}", file_path.display());
        eprintln!();
    }
}
