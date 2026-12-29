// AriaV2SimilarRecallService.swift —AriaV2SimilarRecallService, the similar-recall envelope projection.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// Projects the similar-recall recipe's typed result into the v2 MCP
/// envelope. A recipe failure is operationally unavailable, never a generic
/// result with a different ordering or membership.
public struct AriaV2SimilarRecallService: Sendable {
    public let backend: any AriaV2SimilarRecallBackend
    public let context: AriaV2MemoryOperationContext

    public init(
        backend: any AriaV2SimilarRecallBackend,
        context: AriaV2MemoryOperationContext
    ) {
        self.backend = backend
        self.context = context
    }

    public func recall(arguments: JSONValue) async throws -> JSONValue {
        try await recall(AriaV2SimilarRecallRequest(arguments: arguments))
    }

    public func recall(_ request: AriaV2SimilarRecallRequest) async throws -> JSONValue {
        let output: SimilarRecall.Output
        do {
            output = try await backend.recall(request, context: context)
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return unavailable()
        }

        var rows: [JSONValue] = []
        rows.reserveCapacity(output.matches.count)
        for match in output.matches {
            guard let memoryID = UUID(uuidString: match.id), match.score.isFinite else {
                return unavailable()
            }
            rows.append(Self.match(match, memoryID: memoryID))
        }

        return AriaV2Envelope.success(
            tool: AriaV2SimilarRecallRequest.toolName,
            effect: .read,
            data: .object(["matches": .array(rows)]),
            meta: ["completeness": .string("incomplete")],
            compactText: "Similar recall returned \(rows.count) matches.")
    }

    private func unavailable() -> JSONValue {
        AriaV2Envelope.refusal(
            tool: AriaV2SimilarRecallRequest.toolName,
            error: .init(
                code: "lane_unavailable",
                message: "The whole-record similarity lane is unavailable for this request.",
                retryable: true,
                recovery: .object([
                    "required_operation": .string(AriaV2SimilarRecallRequest.toolName),
                ])))
    }

    private static func match(_ match: PreciseMatch, memoryID: UUID) -> JSONValue {
        var row: [String: JSONValue] = [
            "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID)),
            "room": .string(match.room),
            "excerpt": .string(AriaV2Envelope.compactText(match.content)),
            "score": .double(match.score),
            "fetch": .object([
                "tool": .string("moot_memory_get"),
                "arguments": .object([
                    "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID)),
                ]),
            ]),
        ]
        // The event time rides on every row the AI picks from; absent only when the recipe had no drawer for the hit.
        if let eventTime = match.eventTime { row["event_time"] = .string(ResultComposer.iso8601(eventTime)) }
        return .object(row)
    }
}
