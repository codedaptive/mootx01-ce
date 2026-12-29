// ObsidianStatusPayload.swift
//
// The body of `GET /api/lane/obsidian`: the daemon's `ObsidianStatus`, read
// from the whole `structuredContent` of `moot_community_obsidian_status`. Only
// the keys the state's variant carries pass through; a reason passes through
// `ObsidianReasonCodes.filter`, and a date is kept only when it reads as an
// ISO-8601 timestamp, as the daemon writes it.

import Foundation

/// The sync state, the fields its variant carries, and the last checkpoint.
/// Nil fields are not written.
struct ObsidianStatusPayload: Codable, Equatable, Sendable {
    let state: String
    var pendingCount: Int?
    var totalCount: Int?
    var until: String?
    var retryable: Bool?
    var reason: String?
    var checkpointAt: String?
    var recordCount: Int?

    private enum CodingKeys: String, CodingKey {
        case state, pendingCount, totalCount, until, retryable, reason, checkpointAt, recordCount
    }

    /// Nil unless `state` is a JSON object whose `state` is a known variant
    /// with the fields it requires (`interrupted` and `failed` a reason and
    /// `retryable`, `blocked` a reason), each with its type, and every count
    /// at least zero.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        state = try container.decode(String.self, forKey: .state)
        switch state {
        case "starting", "scanning", "idle", "paused":
            break
        case "synchronizing":
            pendingCount = try container.decodeIfPresent(Int.self, forKey: .pendingCount)
            totalCount = try container.decodeIfPresent(Int.self, forKey: .totalCount)
        case "waiting":
            until = Self.timestamp(try container.decodeIfPresent(String.self, forKey: .until))
        case "interrupted", "failed":
            reason = ObsidianReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            retryable = try container.decode(Bool.self, forKey: .retryable)
        case "blocked":
            reason = ObsidianReasonCodes.filter(try container.decode(String.self, forKey: .reason))
        default:
            throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
        }
        checkpointAt = Self.timestamp(try container.decodeIfPresent(String.self, forKey: .checkpointAt))
        recordCount = try container.decodeIfPresent(Int.self, forKey: .recordCount)
        guard [pendingCount, totalCount, recordCount].allSatisfy({ ($0 ?? 0) >= 0 }) else {
            throw DecodingError.dataCorruptedError(forKey: .recordCount, in: container, debugDescription: "negative count")
        }
    }

    /// `text` when it reads as an ISO-8601 timestamp, with or without
    /// fractional seconds; nil otherwise.
    private static func timestamp(_ text: String?) -> String? {
        guard let text else { return nil }
        let formatter = ISO8601DateFormatter()
        if formatter.date(from: text) != nil { return text }
        formatter.formatOptions.insert(.withFractionalSeconds)
        return formatter.date(from: text) == nil ? nil : text
    }
}
