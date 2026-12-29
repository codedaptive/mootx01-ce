import AriaMCPWire
import Foundation
import LocusKit
import ServingLib

enum AriaV2KnowledgeJournalRequest {
    static func nonEmpty(_ value: String, path: String) throws -> String {
        guard !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw invalid(path: path, message: "Argument '\(path)' must not be empty.")
        }
        return value
    }

    static func optionalNonEmpty(_ value: String?, path: String) throws -> String? {
        try value.map { try nonEmpty($0, path: path) }
    }

    static func subject(_ value: String) throws -> String {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, trimmed.count <= DrawerStore.subjectLengthContract else {
            throw invalid(path: "subject", message: "Argument 'subject' must contain 1–\(DrawerStore.subjectLengthContract) characters.")
        }
        return trimmed
    }

    static func direction(_ value: String?) throws -> AriaV2ConnectionDirection {
        guard let value else { return .both }
        guard let direction = AriaV2ConnectionDirection(rawValue: value) else {
            throw invalid(path: "direction", message: "Argument 'direction' must be outgoing, incoming, or both.")
        }
        return direction
    }

    /// Below one is refused as an invalid argument and above the ceiling clamps.
    ///
    /// The two halves are not symmetric on purpose. A negative or zero limit
    /// is meaningless and, left alone, reaches SQLite as `LIMIT -1` — every
    /// row — so it must be refused rather than quietly corrected. An
    /// over-large limit is a caller asking for more than the surface will
    /// give, which the ceiling already answers; refusing it instead makes a
    /// caller who asked for 10_000 get nothing rather than 500.
    static func limit(_ value: Int64?, defaultValue: Int, maximum: Int, path: String) throws -> Int {
        guard let value else { return defaultValue }
        guard value >= 1 else {
            throw invalid(path: path, message: "Argument '\(path)' must be at least 1.")
        }
        return Int(min(value, Int64(maximum)))
    }

    /// Journal and fact dates: the accept set (`AriaV2Instant`) without
    /// fractional seconds, offset applied.
    static func date(_ value: String?, path: String) throws -> Date? {
        guard let value else { return nil }
        guard let date = AriaV2Instant.date(value, fraction: false) else {
            throw invalid(path: path, message: "Argument '\(path)' must be an ISO-8601 date-time.")
        }
        return date
    }

    static func invalid(path: String, message: String) -> JSONRPCError {
        AriaV2InvalidArgument(path: path, message: message).jsonRPCError
    }
}
