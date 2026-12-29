import Foundation
import AriaMCPWire
import ServingLib

/// The decoded arguments of the hunt and propose tools.
extension AriaV2Contradictions {
    public struct HuntRequest: Sendable, Equatable {
        public let estateID: UUID?
        public let limit: Int

        public init(arguments: JSONValue) throws {
            let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["limit", "estate_id"])
            estateID = try decoder.optionalUUID("estate_id")
            let decodedLimit = Int(try decoder.optionalInteger("limit") ?? 50)
            guard (1...AriaV2Contradictions.maximumCandidates).contains(decodedLimit) else {
                throw AriaV2InvalidArgument(
                    path: "limit",
                    message: "limit must be between 1 and \(AriaV2Contradictions.maximumCandidates)."
                ).jsonRPCError
            }
            limit = decodedLimit
        }
    }

    public struct ProposeRequest: Sendable, Equatable {
        public let analysisReference: String
        public let candidateIDs: [String]
        public let estateID: UUID?

        public init(arguments: JSONValue) throws {
            let decoder = try AriaV2ArgumentDecoder(
                arguments,
                allowedKeys: ["analysis_ref", "candidate_ids", "estate_id"]
            )
            let reference = try decoder.requireString("analysis_ref")
            guard !reference.isEmpty else {
                throw AriaV2InvalidArgument(
                    path: "analysis_ref",
                    message: "analysis_ref must be a non-empty opaque reference.",
                    correction: "Use the analysis_ref returned by moot_hunt_contradictions."
                ).jsonRPCError
            }
            analysisReference = reference
            estateID = try decoder.optionalUUID("estate_id")
            guard case .array(let values)? = decoder.arguments["candidate_ids"] else {
                throw AriaV2InvalidArgument(
                    path: "candidate_ids",
                    message: "Argument 'candidate_ids' must be a non-empty array of opaque candidate IDs.",
                    correction: "Provide the candidate_ids returned by moot_hunt_contradictions."
                ).jsonRPCError
            }
            guard !values.isEmpty, values.count <= AriaV2Contradictions.maximumCandidates else {
                throw AriaV2InvalidArgument(
                    path: "candidate_ids",
                    message: "candidate_ids must contain 1...\(AriaV2Contradictions.maximumCandidates) entries.",
                    correction: "Select at least one and at most 1000 candidate IDs."
                ).jsonRPCError
            }
            let ids = try values.enumerated().map { offset, value -> String in
                guard case .string(let id) = value, !id.isEmpty else {
                    throw AriaV2InvalidArgument(
                        path: "candidate_ids[\(offset)]",
                        message: "candidate_ids entries must be non-empty strings.",
                        correction: "Use opaque candidate IDs returned by the hunt result."
                    ).jsonRPCError
                }
                return id
            }
            guard Set(ids).count == ids.count else {
                throw AriaV2InvalidArgument(
                    path: "candidate_ids",
                    message: "candidate_ids must be unique.",
                    correction: "Remove duplicate candidate IDs."
                ).jsonRPCError
            }
            candidateIDs = ids
        }
    }
}
