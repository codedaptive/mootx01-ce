// CorpusGrowthProbe+MaintainScopedBasis.swift
//
// The default `maintainScopedBasis` of `CorpusGrowthProbe` (CorpusGrowthProbe.swift).

import Foundation
import GeniusLocusKit
import OSLog

public extension CorpusGrowthProbe {
    /// Default for probes without scoped-basis maintenance: always `true`.
    func maintainScopedBasis(now: Date) async throws -> Bool { true }
}
