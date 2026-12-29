// The v2 memory operations: fields, `moot_file_memory`, and the reply helpers
// search and get share. Search and get are in AriaV2MemoryOperations+*.swift.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

public struct AriaV2MemoryOperations: Sendable {
    public let backend: any AriaV2MemoryBackend
    public let context: AriaV2MemoryOperationContext
    let referenceExpansionLimits: ReferenceExpansionLimits

    /// Creates memory operations with the host's resolved reference-expansion limits.
    public init(backend: any AriaV2MemoryBackend, context: AriaV2MemoryOperationContext,
                referenceExpansionLimits: ReferenceExpansionLimits) {
        self.backend = backend
        self.context = context
        self.referenceExpansionLimits = referenceExpansionLimits
    }

    public func file(arguments: JSONValue) async throws -> JSONValue {
        try await file(AriaV2FileMemoryRequest(arguments: arguments))
    }

    public func file(_ request: AriaV2FileMemoryRequest) async throws -> JSONValue {
        let record: AriaV2MemoryRecord
        do {
            record = try await backend.file(request, context: context)
        } catch let failure as AriaV2MemoryPlacementUnavailable {
            return failure.refusal(tool: "moot_file_memory")
        }
        // The caller's omissions, rebuilt from the decoded request: the reply reports what the
        // server defaulted, and only that.
        var sent: [String: JSONValue] = [:]
        if let wing = request.wing { sent["wing"] = .string(wing) }
        if let eventTime = request.eventTime { sent["event_time"] = .string(Self.iso8601(eventTime)) }
        if !request.sensitivityOmitted { sent["sensitivity"] = .string(request.sensitivity.rawValue) }
        let filed: [String: JSONValue] = [
            "memory_id": .string(Self.id(record.memoryID)), "wing": .string(record.wing), "room": .string(record.room),
            "sensitivity": .string(record.sensitivity), "event_time": .string(Self.iso8601(record.eventTime)),
        ]
        let reply = AriaV2FileMemoryConfirmation.file(arguments: .object(sent), server: .object(filed))
        return AriaV2Envelope.success(tool: "moot_file_memory", effect: .write, data: reply.data, meta: Self.meta(), compactText: reply.text)
    }

    static func meta() -> [String: JSONValue] { ["completeness": .string("incomplete")] }
    static func id(_ id: UUID) -> String { AriaV2ArgumentDecoder.canonicalUUID(id) }
    static func fetch(_ id: UUID) -> JSONValue { .object(["tool": .string("moot_memory_get"), "arguments": .object(["memory_id": .string(Self.id(id))])]) }

    static func iso8601(_ date: Date) -> String { ISO8601DateFormatter().string(from: date) }
}
