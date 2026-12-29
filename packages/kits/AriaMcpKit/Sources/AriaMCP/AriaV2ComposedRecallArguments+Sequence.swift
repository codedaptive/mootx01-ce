import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension AriaV2ComposedRecallArguments {
    // MARK: Sequence

    /// The sequence slot: `key` (required), `split`, `unit_order`, `newest_first`.
    static func sequence(_ value: JSONValue) throws -> ComposedSequence {
        let object = try strictObject(value, path: "sequence", allowed: ["key", "split", "unit_order", "newest_first"])
        guard let keyValue = object["key"] else { throw refuse("sequence.key", "is required") }
        let key: SequenceKey
        if keyValue.stringValue == "event_time" {
            key = .eventTime
        } else if keyValue.objectValue != nil {
            let (_, kindValue) = try singleKey(keyValue, path: "sequence.key", allowed: ["chain_position"])
            key = .chainPosition(kind: try kind(kindValue, path: "sequence.key.chain_position"))
        } else {
            throw refuse("sequence.key", "must be \"event_time\" or {\"chain_position\": <kind>}")
        }
        let split: SplitRule
        switch object["split"] {
        case nil: split = Defaults.split
        case .some(let splitValue) where splitValue.stringValue == "whole": split = .whole
        case .some(let splitValue) where splitValue.stringValue == "room_change": split = .roomChange
        case .some(let splitValue) where splitValue.objectValue != nil:
            let (name, body) = try singleKey(splitValue, path: "sequence.split", allowed: ["time_gap", "chain_break"])
            if name == "time_gap" {
                split = .timeGap(seconds: try positive(body, path: "sequence.split.time_gap"))
            } else {
                split = .chainBreak(kind: try kind(body, path: "sequence.split.chain_break"))
            }
        case .some:
            throw refuse("sequence.split",
                         "must be \"whole\", \"room_change\", {\"time_gap\": <seconds>} or {\"chain_break\": <kind>}")
        }
        let unitOrder: UnitOrder
        switch try optionalString(object, "unit_order", path: "sequence.unit_order") {
        case nil: unitOrder = Defaults.unitOrder
        case "first_time": unitOrder = .firstTime
        case "last_time": unitOrder = .lastTime
        case .some:
            throw refuse("sequence.unit_order", "must be one of: first_time, last_time",
                         allowed: ["first_time", "last_time"])
        }
        let newestFirst = try optionalBool(object, "newest_first", path: "sequence.newest_first") ?? Defaults.newestFirst
        return ComposedSequence(key: key, split: split, unitOrder: unitOrder, newestFirst: newestFirst)
    }
}
