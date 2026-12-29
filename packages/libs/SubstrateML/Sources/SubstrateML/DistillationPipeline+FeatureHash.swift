// DistillationPipeline+FeatureHash.swift
//
// Feature hashing and the query fingerprint of `DistillationPipeline` (DistillationPipeline.swift).

import Foundation
import SubstrateTypes
import ContextDistillLib

extension DistillationPipeline {
    /// Fixed seed for feature-to-Fingerprint256 hashing.
    ///
    /// "DISTILLA" encoded as ASCII bytes in big-endian UInt64:
    ///   D=0x44 I=0x49 S=0x53 T=0x54 I=0x49 L=0x4C L=0x4C A=0x41
    ///   → 0x44495354494C4C41
    ///
    /// Changing this constant invalidates all stored distillation fingerprints —
    /// requires a full re-distillation sweep of all clusters.
    /// Must match the conformance vectors.
    public static let featureSimHashSeed: UInt64 = 0x44495354494C4C41

    /// Hash a single feature value string to a Fingerprint256 using the fixed seed.
    ///
    /// Algorithm: mix each UTF-8 byte into the seed state using SplitMix64 avalanche
    /// steps, then expand the resulting 64-bit state to four blocks via SplitMix64.
    /// Deterministic across runs and platforms.
    ///
    /// featureHash("") does not crash; returns a deterministic non-zero fingerprint.
    public static func featureHash(_ value: String) -> Fingerprint256 {
        // Mix each UTF-8 byte into the running state
        var state: UInt64 = featureSimHashSeed
        for byte in value.utf8 {
            // XOR-fold the byte, then apply one SplitMix64 avalanche round
            state ^= UInt64(byte)
            state = state &+ 0x9E3779B97F4A7C15
            state = (state ^ (state >> 30)) &* 0xBF58476D1CE4E5B9
            state = (state ^ (state >> 27)) &* 0x94D049BB133111EB
            state = state ^ (state >> 31)
        }
        // Expand 64-bit state to four 64-bit blocks
        var rng = SplitMix64(seed: state)
        return Fingerprint256(
            block0: rng.next(),
            block1: rng.next(),
            block2: rng.next(),
            block3: rng.next()
        )
    }

    /// Compute the query fingerprint for distilled recall.
    ///
    /// Extracts features from the query string for each feature type, hashes each
    /// feature value via featureHash, then OR-reduces into a single Fingerprint256.
    ///
    /// Called by DistilledRecall at query time — no embedding model inference.
    /// The result is a probe for Hamming NN over the distillation-features-v1 lane.
    public static func queryFingerprint(
        query: String,
        extractFeatures: FeatureExtractor
    ) -> Fingerprint256 {
        var result = Fingerprint256.zero
        for featureType in DistillationFeatureType.allCases {
            let features = extractFeatures(query, featureType)
            for feature in features {
                result = result.union(featureHash(feature.value))
            }
        }
        return result
    }
}
