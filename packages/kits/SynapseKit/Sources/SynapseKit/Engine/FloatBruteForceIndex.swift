// FloatBruteForceIndex.swift
//
// Float-lane brute-force dense index.
//
// Implements the DenseIndex seam for VectorKind.float32 vectors using
// an exact linear scan over a ResidentVectorArray. This is the float
// lane's conformance oracle and its production search path (arch spec §3.1).
//
// Metrics: cosine, L2, dot — via DenseMetric.float(FloatMetric), SynapseKit's
// own float-lane metric type.
//
// Determinism boundary (arch spec §6, §0):
// ─────────────────────────────────────────────────────────────────────
// THIS LANE IS NOT BIT-IDENTICAL ACROSS PLATFORMS.
//
// Float arithmetic (cosine, L2, dot) is reproducible within one
// build/config/platform but is NOT guaranteed bit-identical across
// different hardware. This is a DOCUMENTED
// PROPERTY of IEEE-754 float arithmetic and of the float lane, not
// a bug or an I-7 violation. Tests assert within-config reproducibility
// (same answer every run on the same platform) and recall@k correctness;
// they do NOT and MUST NOT assert four-way bit-identity.
//
// A reviewer must not "fix" the float lane to chase four-way bit-identity.
// The binary lane (BruteForceIndex) is the four-way oracle lane.
// ─────────────────────────────────────────────────────────────────────
//
// Deterministic ordering: the brute-force scan produces a stable result
// by sorting (distance ASC, vecHash ASC, key ASC). The distance is the
// float distance in its natural sense — smaller is nearer — so cosine
// and L2 sort ascending by distance, and dot sorts ascending by negative
// dot product (i.e. descending by similarity, but consistent with the
// "nearer first" contract at the seam).
//
// Thread-safety: FloatBruteForceIndex is an actor. Mutation (build, add,
// remove) is isolated. Search is read-only over the current array.
//
// Shared dense-seam types are changed only through a spec update, never here.

import Foundation
import MootProductIdentity
import OSLog

// MARK: - FloatBruteForceIndex

/// Brute-force exact linear scan for the float32 dense lane.
///
/// Implements DenseIndex for VectorKind.float32 payloads. Every search
/// performs a complete O(n) scan of the resident array. This is correct
/// and required — it is the float lane's conformance oracle.
///
/// Metrics supported: `.float(.cosine)`, `.float(.l2)`, `.float(.dot)`.
/// Passing a binary metric to a FloatBruteForceIndex is a programming
/// error and throws SynapseKitError.invalidPayload.
///
/// Float determinism: reproducible within one build/config. NOT
/// bit-identical across platforms. See the file header.
public actor FloatBruteForceIndex: DenseIndex {

    // MARK: - State

    /// The packed resident array backing all searches.
    ///
    /// May be nil before the first build() call. Search on a nil array
    /// returns an empty result set.
    var array: ResidentVectorArray?

    // MARK: - DenseIndex

    /// Always .bruteForce — this is the float lane's linear-scan oracle.
    nonisolated public var kind: IndexKind { .bruteForce }
}
