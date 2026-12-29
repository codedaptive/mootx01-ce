// AriaV2SynthesisData+JSON.swift — the synthesis result's wire object.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2SynthesisData {
    var json: JSONValue {
        var object: [String: JSONValue] = ["summary": .string(summary), "results": .array(results.map(\.json))]
        if let cues { object["cues"] = .array(cues.map(JSONValue.string)) }
        return .object(object)
    }
}
