// LanPolicyPayload.swift
//
// The body of `GET /api/lane/lan/policy`: the daemon's `LANPolicy`, read from
// the whole `structuredContent` of `moot_community_lan_policy`. Every other
// key is dropped.

import Foundation

/// How many records the LAN sharing policy serves and withholds, and the
/// daemon's one-line description of that policy.
struct LanPolicyPayload: Codable, Equatable, Sendable {
    let eligibleCount: Int
    let ineligibleCount: Int
    let policyDescription: String

    private enum CodingKeys: String, CodingKey {
        case eligibleCount, ineligibleCount, policyDescription
    }

    /// Nil unless `state` is a JSON object with both counts at least zero and a
    /// string description.
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        eligibleCount = try container.decode(Int.self, forKey: .eligibleCount)
        ineligibleCount = try container.decode(Int.self, forKey: .ineligibleCount)
        policyDescription = try container.decode(String.self, forKey: .policyDescription)
        guard eligibleCount >= 0, ineligibleCount >= 0 else {
            throw DecodingError.dataCorruptedError(forKey: .eligibleCount, in: container,
                                                   debugDescription: "negative count")
        }
    }
}
