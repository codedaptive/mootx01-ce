use std::process;

pub(crate) fn usage() -> ! {
    eprintln!("usage: ml-bench [--seed <0xhex>] [--algorithm <name>] [--out <path>] [--quick]");
    eprintln!("Default output: apps/moot-math-speedtest/results/<date>-<hw>/substrate_ml-rust.json");
    eprintln!();
    eprintln!("Algorithms: anomaly, bradley_terry, community_detection, composite_distance,");
    eprintln!("            eigenvalue_centrality, feature_extractors, fft, float_simhash,");
    eprintln!("            info_theory, lattice_distance, llm_calibration, moment_summary,");
    eprintln!("            nmf, random_walks, temporal_compression,
            qid_adjacency, matrix_decayed_projection, all (default: all)");
    process::exit(2);
}
