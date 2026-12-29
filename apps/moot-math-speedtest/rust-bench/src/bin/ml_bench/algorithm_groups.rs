use std::time::Duration;

use harness::SplitMix64;

use super::measurement::Measurement;
use super::measure_anomaly::measure_anomaly;
use super::measure_bradley_terry::measure_bradley_terry;
use super::measure_community_detection::measure_community_detection;
use super::measure_composite_distance::measure_composite_distance;
use super::measure_eigenvalue_centrality::measure_eigenvalue_centrality;
use super::measure_feature_extractors::measure_feature_extractors;
use super::measure_fft::measure_fft;
use super::measure_float_simhash::measure_float_simhash;
use super::measure_info_theory::measure_info_theory;
use super::measure_lattice_distance::measure_lattice_distance;
use super::measure_llm_calibration::measure_llm_calibration;
use super::measure_matrix_decayed_projection::measure_matrix_decayed_projection;
use super::measure_moment_summary::measure_moment_summary;
use super::measure_nmf::measure_nmf;
use super::measure_qid_adjacency::measure_qid_adjacency;
use super::measure_random_walks::measure_random_walks;
use super::measure_temporal_compression::measure_temporal_compression;

// The element type of ALGORITHM_GROUPS, kept beside it: it names nothing else.
pub(crate) type MeasureAlgorithm = fn(&mut SplitMix64, Duration, Duration) -> Vec<Measurement>;

// Validation and dispatch share this registry so every accepted group has a workload.
pub(crate) const ALGORITHM_GROUPS: [(&str, MeasureAlgorithm); 17] = [
    ("anomaly", measure_anomaly),
    ("bradley_terry", measure_bradley_terry),
    ("community_detection", measure_community_detection),
    ("composite_distance", measure_composite_distance),
    ("eigenvalue_centrality", measure_eigenvalue_centrality),
    ("feature_extractors", measure_feature_extractors),
    ("fft", measure_fft),
    ("float_simhash", measure_float_simhash),
    ("info_theory", measure_info_theory),
    ("lattice_distance", measure_lattice_distance),
    ("llm_calibration", measure_llm_calibration),
    ("moment_summary", measure_moment_summary),
    ("nmf", measure_nmf),
    ("random_walks", measure_random_walks),
    ("temporal_compression", measure_temporal_compression),
    ("qid_adjacency", measure_qid_adjacency),
    ("matrix_decayed_projection", measure_matrix_decayed_projection),
];
