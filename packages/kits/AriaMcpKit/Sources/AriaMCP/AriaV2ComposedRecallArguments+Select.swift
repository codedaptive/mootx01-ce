import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension AriaV2ComposedRecallArguments {
    // MARK: Select

    /// The select slot: `score`, `aggregate`, `thresholds`, `revisions`,
    /// `pick` (required).
    static func select(_ value: JSONValue) throws -> ComposedSelect {
        let object = try strictObject(
            value, path: "select", allowed: ["score", "aggregate", "thresholds", "revisions", "pick"])
        var score: [ScoreSignal] = []
        if let scoreValue = object["score"] {
            guard let items = scoreValue.arrayValue else { throw refuse("select.score", "must be an array") }
            for (index, item) in items.enumerated() {
                let signal = try self.signal(item, path: "select.score[\(index)]")
                guard !score.contains(signal) else {
                    throw refuse("select.score[\(index)]", "names `\(signal.rawValue)` more than once")
                }
                score.append(signal)
            }
        }
        let aggregate: ScoreAggregate
        switch try optionalString(object, "aggregate", path: "select.aggregate") {
        case nil: aggregate = Defaults.aggregate
        case "max": aggregate = .max
        case "sum": aggregate = .sum
        case "mean": aggregate = .mean
        case .some:
            throw refuse("select.aggregate", "must be one of: max, sum, mean", allowed: ["max", "sum", "mean"])
        }
        var thresholds: [UnitThreshold] = []
        if let thresholdsValue = object["thresholds"] {
            guard let items = thresholdsValue.arrayValue else { throw refuse("select.thresholds", "must be an array") }
            for (index, item) in items.enumerated() {
                let op = try threshold(item, path: "select.thresholds[\(index)]")
                switch op {
                case .floor(let signal, _), .topN(let signal, _), .topBand(let signal, _):
                    guard score.contains(signal) else {
                        throw refuse("select.thresholds[\(index)]",
                                     "reads the `\(signal.rawValue)` column, which select.score does not request")
                    }
                case .timeWindow, .lastUnits:
                    break
                }
                thresholds.append(op)
            }
        }
        let revisions = try optionalBool(object, "revisions", path: "select.revisions") ?? Defaults.revisions
        let pick: PickMode
        switch try optionalString(object, "pick", path: "select.pick") {
        case nil: throw refuse("select.pick", "is required")
        case "latest": pick = .latest
        case "trace": pick = .trace
        case "change": pick = .change
        case .some:
            throw refuse("select.pick", "must be one of: latest, trace, change", allowed: ["latest", "trace", "change"])
        }
        return ComposedSelect(score: score, aggregate: aggregate, thresholds: thresholds, revisions: revisions, pick: pick)
    }

    /// One threshold op: exactly one of `floor`, `top_n`, `top_band`,
    /// `time_window`, `last_units`.
    private static func threshold(_ value: JSONValue, path: String) throws -> UnitThreshold {
        let (name, body) = try singleKey(
            value, path: path, allowed: ["floor", "top_n", "top_band", "time_window", "last_units"])
        let inner = "\(path).\(name)"
        switch name {
        case "floor":
            let object = try strictObject(body, path: inner, allowed: ["signal", "value"])
            return .floor(signal: try requiredSignal(object, path: inner),
                          value: try requiredNumber(object, "value", path: "\(inner).value"))
        case "top_n":
            let object = try strictObject(body, path: inner, allowed: ["signal", "n"])
            guard let n = try optionalPositive(object, "n", path: "\(inner).n") else {
                throw refuse("\(inner).n", "is required")
            }
            return .topN(signal: try requiredSignal(object, path: inner), n: n)
        case "top_band":
            let object = try strictObject(body, path: inner, allowed: ["signal", "fraction"])
            let fraction = try requiredNumber(object, "fraction", path: "\(inner).fraction")
            guard fraction >= 0, fraction <= 1 else { throw refuse("\(inner).fraction", "must be between 0 and 1") }
            return .topBand(signal: try requiredSignal(object, path: inner), fraction: fraction)
        case "time_window":
            return .timeWindow(seconds: try positive(body, path: inner))
        default:
            return .lastUnits(k: try positive(body, path: inner))
        }
    }

    private static func requiredSignal(_ object: [String: JSONValue], path: String) throws -> ScoreSignal {
        guard let value = object["signal"] else { throw refuse("\(path).signal", "is required") }
        return try signal(value, path: "\(path).signal")
    }

    private static func signal(_ value: JSONValue, path: String) throws -> ScoreSignal {
        guard let raw = value.stringValue, let signal = ScoreSignal(rawValue: raw) else {
            throw refuse(path, "must be one of: bm25, span, fact", allowed: ["bm25", "span", "fact"])
        }
        return signal
    }
}
