// ReviewMode+JSON.swift
// JSON encoding of ReviewMode; discriminator "status".

import AriaMCP
import ServingLib

extension ReviewMode {
    func toJSONValue() -> JSONValue {
        switch self {
        case .available(let k):
            return .object([
                "kind": .string(k.rawValue),
                "status": .string("available"),
            ])
        case .due(let k):
            return .object([
                "kind": .string(k.rawValue),
                "status": .string("due"),
            ])
        case .inProgress(let k, let sessionID):
            return .object([
                "kind": .string(k.rawValue),
                "status": .string("inProgress"),
                "sessionID": .string(sessionID.uuidString.lowercased()),
            ])
        case .completed(let k, let receipt):
            return .object([
                "kind": .string(k.rawValue),
                "status": .string("completed"),
                "receipt": receipt.toJSONValue(),
            ])
        case .blocked(let k, let reason):
            return .object([
                "kind": .string(k.rawValue),
                "status": .string("blocked"),
                "reason": .string(reason),
            ])
        }
    }
}
