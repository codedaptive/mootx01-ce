// AriaV2TranscriptRecallRequest.swift — the moot_memory_recall_transcript request contract.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

/// The intentionally small v2 contract for the strict transcript vertical.
/// Transcript eligibility and the fixed rerank composition belong to the
/// lower recipe; this boundary accepts only the source-backed public inputs.
public struct AriaV2TranscriptRecallRequest: Sendable, Equatable {
    public static let toolName = "moot_memory_recall_transcript"

    public let query: String
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["query", "estate_id"])
        let rawQuery = try decoder.requireString("query")
        let trimmedQuery = rawQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedQuery.isEmpty else {
            throw AriaV2InvalidArgument(
                path: "query",
                message: "Argument 'query' must not be empty.").jsonRPCError
        }
        // Classification and strict rerank consume the caller's original
        // query bytes. Trimming is validation only; changing the query here
        // would make Swift diverge from the pinned cross-port recipe.
        query = rawQuery
        estateID = try decoder.optionalUUID("estate_id")
    }
}
