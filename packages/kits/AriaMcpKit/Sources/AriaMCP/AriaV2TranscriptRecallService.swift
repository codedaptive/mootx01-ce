// AriaV2TranscriptRecallService.swift —AriaV2TranscriptRecallService, the strict transcript envelope projection.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// Projects the strict recipe's typed result into the v2 MCP envelope.
/// A non-applied outcome is operationally unavailable, never a successful
/// generic result with a different ordering or membership.
public struct AriaV2TranscriptRecallService: Sendable {
    public let backend: any AriaV2TranscriptRecallBackend
    public let context: AriaV2MemoryOperationContext

    public init(
        backend: any AriaV2TranscriptRecallBackend,
        context: AriaV2MemoryOperationContext
    ) {
        self.backend = backend
        self.context = context
    }

    public func recall(arguments: JSONValue) async throws -> JSONValue {
        try await recall(AriaV2TranscriptRecallRequest(arguments: arguments))
    }

    public func recall(_ request: AriaV2TranscriptRecallRequest) async throws -> JSONValue {
        let output: TranscriptRecall.Output
        do {
            output = try await backend.recall(request, context: context)
        } catch let error as JSONRPCError {
            throw error
        } catch {
            return unavailable()
        }

        guard output.outcome.status == .applied else {
            return unavailable(outcome: output.outcome)
        }

        var rows: [JSONValue] = []
        rows.reserveCapacity(output.matches.count)
        for match in output.matches {
            guard let memoryID = UUID(uuidString: match.id), match.score.isFinite else {
                return unavailable(outcome: output.outcome)
            }
            rows.append(Self.match(match, memoryID: memoryID))
        }

        let data: JSONValue = .object([
            "matches": .array(rows),
            "strict_rerank": Self.evidence(output.outcome),
        ])
        return AriaV2Envelope.success(
            tool: AriaV2TranscriptRecallRequest.toolName,
            effect: .read,
            data: data,
            meta: ["completeness": .string("incomplete")],
            compactText: "Strict transcript recall returned \(rows.count) matches.")
    }

    private func unavailable(
        outcome: StrictTranscriptRerankOutcome? = nil
    ) -> JSONValue {
        var recovery: [String: JSONValue] = [
            "required_operation": .string(AriaV2TranscriptRecallRequest.toolName),
        ]
        if let outcome {
            recovery["strict_rerank"] = Self.evidence(outcome)
        }
        return AriaV2Envelope.refusal(
            tool: AriaV2TranscriptRecallRequest.toolName,
            error: .init(
                code: "rerank_unavailable",
                message: "Strict transcript reranking is unavailable for this request.",
                retryable: true,
                recovery: .object(recovery)))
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

    private static func evidence(_ outcome: StrictTranscriptRerankOutcome) -> JSONValue {
        var evidence: [String: JSONValue] = [
            "status": .string(outcome.status.rawValue),
            "policy_version": .string(outcome.policyVersion),
            "fresh_head_candidates": .integer(Int64(outcome.freshHeadCandidates)),
            "scored_head_candidates": .integer(Int64(outcome.scoredHeadCandidates)),
            "freshness_verified": .bool(outcome.freshnessVerified),
        ]
        if let reason = outcome.reason { evidence["reason"] = .string(reason.rawValue) }
        if let modelID = outcome.encoderModelID { evidence["encoder_model_id"] = .string(modelID) }
        if let modelVersion = outcome.encoderModelVersion { evidence["encoder_model_version"] = .string(modelVersion) }
        if let queryDimension = outcome.queryDimension { evidence["query_dimension"] = .integer(Int64(queryDimension)) }
        if let profile = outcome.classifierProfileID { evidence["classifier_profile"] = .string(profile) }
        if let revision = outcome.classifierModelRevision { evidence["classifier_model_revision"] = .string(revision) }
        if let pool = outcome.validatedPoolLimit { evidence["pool"] = .integer(Int64(pool)) }
        if let head = outcome.validatedHeadLimit { evidence["head"] = .integer(Int64(head)) }
        if let spans = outcome.validatedSpansLimit { evidence["spans"] = .integer(Int64(spans)) }
        if let rrfK = outcome.validatedRRFK { evidence["rrf_k"] = .integer(Int64(rrfK)) }
        if let servingGeneration = outcome.servingGeneration {
            evidence["serving_generation"] = .integer(servingGeneration)
        }
        return .object(evidence)
    }
}
