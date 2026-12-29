// Argument validators the v2 memory request decoders share
// (`moot_file_memory`, `moot_memory_search`, `moot_memory_get`).

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

extension AriaV2FileMemoryRequest {
    static func nonEmpty(_ value: String, path: String) throws -> String {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw invalid(path: path, message: "Argument '\(path)' must not be empty.") }
        return trimmed
    }

    /// The trimmed subject, at most `DrawerStore.subjectLengthContract`
    /// (120) grapheme clusters. Over the contract, the refusal names no count
    /// in its message (ARIA_MCP_INTERFACE `moot_file_memory`), so
    /// a caller compresses the subject rather than trimming it to a number;
    /// the correction states the contract. Byte-identical to Rust
    /// `V2FileMemoryRequest::decode`.
    static func subject(_ value: String) throws -> String {
        let normalized = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !normalized.isEmpty, normalized.count <= DrawerStore.subjectLengthContract else {
            throw AriaV2InvalidArgument(
                path: "subject",
                message: "exceeds the subject length contract",
                correction: "provide at most \(DrawerStore.subjectLengthContract) grapheme clusters"
            ).jsonRPCError
        }
        return normalized
    }

    /// A caller instant in the accept set (`AriaV2Instant`), fractional
    /// seconds allowed (dataset and JSON date encoders emit `.000`), offset
    /// applied, so the memory files on the instant the caller wrote.
    static func date(_ raw: String?, path: String) throws -> Date? {
        guard let raw else { return nil }
        guard let date = AriaV2Instant.date(raw, fraction: true) else {
            throw invalid(path: path, message: "Argument '\(path)' must be an ISO-8601 instant.")
        }
        return date
    }

    static func enumValue<T: RawRepresentable & CaseIterable>(_ raw: String, path: String, type: T.Type) throws -> T where T.RawValue == String {
        guard let value = T(rawValue: raw) else {
            // Derive the allowed list from all declared cases so the refusal
            // carries both fields required by the v2 refusal shape rule.
            // jsonRPCError sorts allowed at emission; no sort needed here.
            throw AriaV2InvalidArgument(
                path: path,
                message: "Argument '\(path)' has an unsupported value '\(AriaV2InvalidArgument.echo(raw))'.",
                allowed: T.allCases.map(\.rawValue),
                correction: "use a documented \(path) value"
            ).jsonRPCError
        }
        return value
    }

    static func invalid(path: String, message: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: path, message: message).jsonRPCError
    }
}
