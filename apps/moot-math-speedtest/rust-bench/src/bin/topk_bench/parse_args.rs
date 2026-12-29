use std::env;
use std::process;

use moot_math_speedtest::DEFAULT_SEED;
use substrate_kernel::kernel::KernelKind;

use super::args::Args;
use super::usage::usage;

const DEFAULT_N: &[usize] = &[256, 1024, 4096, 16384, 65536, 262144, 1048576];
const DEFAULT_K: &[usize] = &[1, 4, 10, 32, 100];

fn parse_seed(s: &str) -> u64 {
    let s = s.strip_prefix("0x").unwrap_or(s);
    u64::from_str_radix(s, 16).unwrap_or_else(|e| {
        eprintln!("invalid seed: {e}");
        process::exit(2);
    })
}

fn parse_list(s: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return None;
        }
        let v: usize = trimmed.parse().ok()?;
        out.push(v);
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub(crate) fn parse_args() -> Args {
    let argv: Vec<String> = env::args().collect();
    let mut args = Args {
        seed: DEFAULT_SEED,
        kernel: None,
        n_list: DEFAULT_N.to_vec(),
        k_list: DEFAULT_K.to_vec(),
        out: None,
        quick: false,
        metric: "hamming".to_string(),
    };
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "--seed" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                args.seed = parse_seed(&argv[i]);
            }
            "--kernel" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                args.kernel = Some(KernelKind::parse(&argv[i]).unwrap_or_else(|| {
                    eprintln!("unknown kernel: {}", argv[i]);
                    process::exit(2);
                }));
            }
            "--n" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                args.n_list = parse_list(&argv[i]).unwrap_or_else(|| {
                    eprintln!("invalid --n list: {}", argv[i]);
                    process::exit(2);
                });
            }
            "--k" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                args.k_list = parse_list(&argv[i]).unwrap_or_else(|| {
                    eprintln!("invalid --k list: {}", argv[i]);
                    process::exit(2);
                });
            }
            "--out" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                args.out = Some(argv[i].clone());
            }
            "--metric" => {
                i += 1;
                if i >= argv.len() {
                    usage();
                }
                if argv[i] != "hamming" && argv[i] != "jaccard" {
                    eprintln!("unknown metric: {}", argv[i]);
                    process::exit(2);
                }
                args.metric = argv[i].clone();
            }
            "--quick" => {
                args.quick = true;
            }
            "--help" | "-h" => usage(),
            _ => usage(),
        }
        i += 1;
    }
    args
}
