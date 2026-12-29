// SeedMode.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

// MARK: - Seed mode

/// Controls which seeds the bounded concept miner explores.
///
/// `.single` (default) seeds only from frequent single attributes.
/// `.multi` additionally seeds from frequent
/// 2-attribute combinations, generating more concepts in contexts
/// where 2-attribute pairs co-occur frequently without being dominated
/// by a single-attribute seed. The miner's bounding contract holds in
/// both modes: no full lattice enumeration, dedup by intent, truncation
/// to `maxConcepts`.
public enum SeedMode: Hashable, Codable, Sendable {
    /// Single-attribute seeds only (the default).
    case single
    /// Single-attribute plus frequent 2-attribute pair seeds.
    case multi
}
