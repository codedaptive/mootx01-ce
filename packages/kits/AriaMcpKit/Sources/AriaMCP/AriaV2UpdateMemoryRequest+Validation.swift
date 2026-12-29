// Argument validators the v2 mutation request decoders share
// (`moot_update_memory`, `moot_move_memory`, `moot_link_memories`).

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2UpdateMemoryRequest {
    static func nonEmpty(_ value: String, path: String) throws -> String {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw AriaV2InvalidArgument(path: path, message: "Argument '\(path)' must not be empty.").jsonRPCError
        }
        return trimmed
    }

    static func subject(_ value: String) throws -> String {
        // Trim and reject emptiness first, then count the trimmed subject's
        // grapheme clusters against the 120-cluster contract.
        let result = try nonEmpty(value, path: "subject")
        guard result.count <= DrawerStore.subjectLengthContract else {
            throw AriaV2InvalidArgument(path: "subject", message: "Argument 'subject' exceeds the subject length contract.").jsonRPCError
        }
        return result
    }

    static func enumValue<T: RawRepresentable & CaseIterable>(_ value: String, path: String, type: T.Type) throws -> T where T.RawValue == String {
        guard let result = T(rawValue: value) else {
            // Derive the allowed list from all declared cases so the refusal
            // carries both fields required by the v2 refusal shape rule.
            // jsonRPCError sorts allowed at emission; no sort needed here.
            throw AriaV2InvalidArgument(
                path: path,
                message: "Unsupported \(path) '\(AriaV2InvalidArgument.echo(value))'.",
                allowed: T.allCases.map(\.rawValue),
                correction: "use a documented \(path) value"
            ).jsonRPCError
        }
        return result
    }

    static func missing(_ field: String, for mutation: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: field, message: "mutation '\(mutation)' requires '\(field)'.").jsonRPCError
    }

    static func onlyValid(_ field: String, for mutation: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: field, message: "'\(field)' is only valid for mutation '\(mutation)'.").jsonRPCError
    }
}
