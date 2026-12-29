// distillation_pipeline/distillation_pipeline_feature_hash.rs
//
// Feature hashing of `DistillationPipeline`: the seed, `feature_hash` and
// `query_fingerprint` (mirrors DistillationPipeline+FeatureHash.swift).

use substrate_types::fingerprint256::Fingerprint256;

use crate::typed_decay_weighting::DistillationFeatureType;

use super::{DistillationPipeline, FeatureExtractor};

impl DistillationPipeline {
    /// Fixed seed for feature-to-Fingerprint256 hashing.
    ///
    /// "DISTILLA" encoded as ASCII bytes in big-endian u64:
    ///   D=0x44 I=0x49 S=0x53 T=0x54 I=0x49 L=0x4C L=0x4C A=0x41
    ///   → 0x44495354494C4C41
    ///
    /// Changing this constant invalidates all stored distillation fingerprints —
    /// requires a full re-distillation sweep of all clusters.
    /// Must match across implementations (conformance gate).
    pub const FEATURE_SIM_HASH_SEED: u64 = 0x44495354494C4C41;

    /// Hash a single feature value string to a Fingerprint256 using the fixed seed.
    ///
    /// Algorithm: mix each UTF-8 byte into the seed state using SplitMix64 avalanche
    /// steps, then expand the resulting 64-bit state to four blocks via SplitMix64.
    /// Deterministic and bit-identical across implementations.
    ///
    /// feature_hash("") does not panic; returns a deterministic non-zero fingerprint.
    pub fn feature_hash(value: &str) -> Fingerprint256 {
        let mut state: u64 = Self::FEATURE_SIM_HASH_SEED;
        for byte in value.bytes() {
            // XOR-fold the byte, then apply one SplitMix64 avalanche round (state updated in place)
            state ^= byte as u64;
            state = state.wrapping_add(0x9E3779B97F4A7C15);
            state ^= state >> 30;
            state = state.wrapping_mul(0xBF58476D1CE4E5B9);
            state ^= state >> 27;
            state = state.wrapping_mul(0x94D049BB133111EB);
            state ^= state >> 31;
        }
        // Expand 64-bit state to four 64-bit blocks via SplitMix64 next()
        let block0 = Self::split_mix64_next(&mut state);
        let block1 = Self::split_mix64_next(&mut state);
        let block2 = Self::split_mix64_next(&mut state);
        let block3 = Self::split_mix64_next(&mut state);
        Fingerprint256::new(block0, block1, block2, block3)
    }

    /// Compute the query fingerprint for distilled recall.
    ///
    /// Extracts features from the query string for each feature type, hashes each
    /// feature value via feature_hash, then OR-reduces into a single Fingerprint256.
    ///
    /// Called by DistilledRecall at query time — no embedding model inference.
    /// The result is a probe for Hamming NN over the distillation-features-v1 lane.
    pub fn query_fingerprint(
        query: &str,
        extract_features: FeatureExtractor,
    ) -> Fingerprint256 {
        // Iterate over all four feature types — DistillationFeatureType has no CaseIterable;
        // the fixed array below defines the order.
        const ALL_TYPES: [DistillationFeatureType; 4] = [
            DistillationFeatureType::Entity,
            DistillationFeatureType::Relation,
            DistillationFeatureType::Temporal,
            DistillationFeatureType::Numerical,
        ];
        let mut result = Fingerprint256::ZERO;
        for feature_type in ALL_TYPES {
            let features = extract_features(query, feature_type);
            for feature in features {
                result = result.zip4(&Self::feature_hash(&feature.value), |a, b| a | b);
            }
        }
        result
    }

    // MARK: - Private helpers

    /// Advance a SplitMix64 RNG state by one step and return the output.
    ///
    /// State is updated in place. Output is the mixed value after the state increment.
    /// Output is bit-for-bit reproducible across implementations.
    #[inline]
    fn split_mix64_next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}
