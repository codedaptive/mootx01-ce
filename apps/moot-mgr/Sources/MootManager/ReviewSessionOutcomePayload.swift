// ReviewSessionOutcomePayload.swift
//
// The outcome of a review session request (`ReviewSessionOutcome` in the
// Community contract), read from the whole `structuredContent` of
// `moot_community_review_session`. It is the body of
// `GET /api/lane/review/session`.
//
// `skippedCount` (records above the caller's unlock left out of the session) is
// the contract's (MOOT_MGR_SPEC §17.2); it is read as optional, so a session
// reply without it is still accepted, and it is written only when present.

import Foundation

/// `outcome`, with the session (`session`) or the filtered reason (`blocked`),
/// and `skippedCount` when the reply carries one. Absent fields are not written.
struct ReviewSessionOutcomePayload: Codable, Equatable, Sendable {
    let outcome: String
    let session: ReviewSessionPayload?
    let reason: String?
    let skippedCount: Int?

    private enum WireKeys: String, CodingKey {
        case outcome, session, reason, skippedCount
    }

    /// Nil unless `state` is a JSON object whose `outcome` is `session` with a
    /// session that reads, or `blocked` with a string reason; a `skippedCount`,
    /// when present, must be an integer of at least zero.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        outcome = try container.decode(String.self, forKey: .outcome)
        switch outcome {
        case "session":
            session = try container.decode(ReviewSessionPayload.self, forKey: .session)
            reason = nil
        case "blocked":
            session = nil
            reason = ReviewReasonCodes.filter(try container.decode(String.self, forKey: .reason))
        default:
            throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
        }
        skippedCount = try container.decodeIfPresent(Int.self, forKey: .skippedCount)
        guard (skippedCount ?? 0) >= 0 else {
            throw DecodingError.dataCorruptedError(forKey: .skippedCount, in: container, debugDescription: "negative")
        }
    }
}
