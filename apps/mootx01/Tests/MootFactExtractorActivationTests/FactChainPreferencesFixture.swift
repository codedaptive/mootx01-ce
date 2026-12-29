import Foundation
import GeniusLocusKit
import Testing
@testable import MootFactExtractorActivation

extension FactChainPreferences {
    static func splitting(_ fact: inout [String: Any]) -> FactChainPreferences {
        var rows: [EstatePreferenceRow: String] = [:]
        for (key, row) in [("judge", EstatePreferenceRow.factJudge), ("threshold_mode", .factThresholdMode),
                           ("extractor_unit", .factExtractorUnit)] {
            guard let value = fact.removeValue(forKey: key) else { continue }
            rows[row] = value as? String ?? String(describing: value)
        }
        let levels = (fact.removeValue(forKey: "levels") as? [String: String]) ?? [:]
        return FactChainPreferences(rows: rows, levels: levels)
    }
}

/// One Apple build case: the master gate, what `available` and `make` answer,
/// and the extractor's provider ID and the log lines the contract expects.
struct AppleBuildRow: Sendable, CustomTestStringConvertible {
    let name: String
    let master: EstatePreferenceValue
    let available: Bool
    let makes: Bool
    let providerID: String?
    let logged: [String]
    var testDescription: String { name }
}

let unavailableLine = "mootx01: Apple Foundation Models fact extractor is selected but unavailable"
