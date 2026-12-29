// AriaV2CompactMemory+JSON.swift — the compact memory row's wire object.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2CompactMemory {
    var json: JSONValue {
        var object: [String: JSONValue] = [
            "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID)),
            "fetch": .object(["tool": .string("moot_memory_get"), "arguments": .object(["memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID))])]),
        ]
        if let subject { object["subject"] = .string(subject) }
        if let score { object["score"] = .double(score) }
        if let provenance { object["provenance"] = .string(provenance) }
        if let context { object["context"] = .string(context) }
        if let excerpt { object["excerpt"] = .string(AriaV2Envelope.compactText(excerpt)) }
        if let eventTime { object["event_time"] = .string(ResultComposer.iso8601(eventTime)) }
        return .object(object)
    }
}
