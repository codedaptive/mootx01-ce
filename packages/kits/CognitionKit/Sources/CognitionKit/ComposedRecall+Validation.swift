import Foundation
import GeniusLocusKit
import LocusKit

extension ComposedRecall {
    // MARK: - Validation

    /// Refuse a configuration the executor cannot run as written. Every rule
    /// here is checked before any estate read.
    static func validate(_ config: ComposedRecallConfig, asOf: Date?) throws {
        func refuse(_ parameter: String, _ reason: String) -> RecipeError {
            .invalidConfiguration(parameter: parameter, reason: reason)
        }
        guard !config.gather.isEmpty else {
            throw refuse("gather", "names no source; at least one is required")
        }
        for (index, source) in config.gather.enumerated() {
            switch source {
            case .search(let door, _, let limit):
                if door.isEmpty { throw refuse("gather[\(index)].search.door", "is empty") }
                if limit < 1 { throw refuse("gather[\(index)].search.limit", "must be at least 1, got \(limit)") }
            case .chain(let anchorIDs, let kinds, _, let depth):
                if anchorIDs.isEmpty { throw refuse("gather[\(index)].chain.anchorIDs", "is empty") }
                if kinds.isEmpty { throw refuse("gather[\(index)].chain.kinds", "is empty") }
                if depth < 1 { throw refuse("gather[\(index)].chain.depth", "must be at least 1, got \(depth)") }
            }
        }
        var requested: Set<ScoreSignal> = []
        for signal in config.select.score where !requested.insert(signal).inserted {
            throw refuse("select.score", "names `\(signal.rawValue)` more than once")
        }
        for op in config.select.thresholds {
            switch op {
            case .floor(let signal, _), .topN(let signal, _), .topBand(let signal, _):
                if !requested.contains(signal) {
                    throw refuse("select.thresholds",
                                 "reads the `\(signal.rawValue)` column, which select.score does not request")
                }
            case .timeWindow:
                if asOf == nil { throw refuse("select.thresholds", "a time-window threshold needs an as_of") }
            case .lastUnits:
                break
            }
        }
        if config.limit < 1 { throw refuse("limit", "must be at least 1, got \(config.limit)") }
        if config.unitBudgetChars < 1 {
            throw refuse("unitBudgetChars", "must be at least 1, got \(config.unitBudgetChars)")
        }
    }

    /// The refusal for a threshold the GLK operator refused.
    static func refusal(_ error: ComposedRecallError) -> RecipeError {
        switch error {
        case .absentColumn(let signal):
            return .invalidConfiguration(
                parameter: "select.thresholds",
                reason: "reads the `\(signal.rawValue)` column, which a unit does not carry (its source is not registered)")
        case .timeWindowWithoutAsOf:
            return .invalidConfiguration(parameter: "select.thresholds", reason: "a time-window threshold needs an as_of")
        }
    }
}
