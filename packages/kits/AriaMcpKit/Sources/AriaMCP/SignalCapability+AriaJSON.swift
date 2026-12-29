import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import ServingLib

/// One non-loading projection shared by recipe discovery and estate status.
extension SignalCapability {
    var ariaJSON: JSONValue {
        var value: [String: JSONValue] = [
            "kind": .string(kind.rawValue), "model": .string(model),
            "resolvedModelID": .string(resolvedModelID),
            "supportedScopes": .array(supportedScopes.map(JSONValue.string)),
            "resultKind": .string(resultKind), "availability": .string(availability),
        ]
        if let reason { value["reason"] = .string(reason) }
        return .object(value)
    }
}
