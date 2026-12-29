// FloatRankFixture.swift
//
// The float ranking fixture shared with the Rust port (FloatLaneStoreTests).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

// MARK: - Shared cross-language rank fixture

/// The deterministic fixture. Five 4-d vectors plus a probe; cosine ranking is
/// unambiguous (no ties), so the item-ID order is fixed. Keep it byte-for-byte
/// identical to the conformance copy.
///
/// Probe = [1, 1, 0, 0] (unit direction along the x=y diagonal of the first
/// two axes). Expected cosine-nearest order, computed by hand:
///   v_ab = [2, 2, 0, 0]  → same direction as probe        → cos 1.000 (nearest)
///   v_a  = [1, 0, 0, 0]  → 45° off probe                  → cos 0.707
///   v_ad = [3, 0, 0, 1]  → mostly x, small w              → cos 0.671
///   v_d  = [0, 0, 0, 5]  → orthogonal to probe            → cos 0.000
///   v_neg= [-1,-1, 0, 0] → opposite direction             → cos -1.000 (farthest)
/// → rank order: ab, a, ad, d, neg
enum FloatRankFixture {
    static let modelID = "rank-model"
    static let modelVersion = "1"
    static let probe: [Float] = [1, 1, 0, 0]
    static let expectedOrder = ["v_ab", "v_a", "v_ad", "v_d", "v_neg"]
    /// FARTHEST (anti-similarity) order — the most DISSIMILAR first. Distances
    /// are all distinct (no ties), so this is the exact reverse of
    /// `expectedOrder`: v_neg (cos −1) → … → v_ab (cos 1). The result MUST
    /// produce this identical order via `findFarthestFloat`. Keep in sync with
    /// the shared conformance expectation.
    static let expectedFarthestOrder = ["v_neg", "v_d", "v_ad", "v_a", "v_ab"]
    static let vectors: [(String, [Float])] = [
        ("v_a",   [1, 0, 0, 0]),
        ("v_ab",  [2, 2, 0, 0]),
        ("v_ad",  [3, 0, 0, 1]),
        ("v_d",   [0, 0, 0, 5]),
        ("v_neg", [-1, -1, 0, 0]),
    ]
}
