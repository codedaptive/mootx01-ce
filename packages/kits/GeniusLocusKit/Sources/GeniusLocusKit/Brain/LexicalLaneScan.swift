import Foundation
import LocusKit
import SubstrateML

// MARK: - Shared lexical lane scan

/// One lexical retrieval pass's classified output — the tier-2/3 half
/// of the tiered search, factored so `tieredContradictionSearch` (the
/// read verb) and `proposeConflictTunnels` (the filing pass)
/// consume the IDENTICAL retrieval + cue screen. `tier2Ranked` /
/// `tier3Ranked` are ranked (`rankLexical`) and UNCAPPED — each
/// consumer applies its own fetch budget.
internal struct LexicalLaneScan: Sendable {
    let vectorStoreAvailable: Bool
    let probesScanned: Int
    /// Qualifying candidates seen per lane BEFORE any cap.
    let tier2Candidates: Int
    let tier3Candidates: Int
    let tier2Ranked: [TierFinding]
    let tier3Ranked: [TierFinding]

    static let empty = LexicalLaneScan(
        vectorStoreAvailable: true, probesScanned: 0,
        tier2Candidates: 0, tier3Candidates: 0,
        tier2Ranked: [], tier3Ranked: [])
}
