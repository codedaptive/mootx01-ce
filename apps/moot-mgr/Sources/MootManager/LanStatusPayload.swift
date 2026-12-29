// LanStatusPayload.swift
//
// The body of `GET /api/lane/lan`: the daemon's `LANStatus`, read from the
// whole `structuredContent` of `moot_community_lan_status`. Only the keys the
// state's variant carries pass through; a reason passes through
// `LanReasonCodes.filter`.

import Foundation

/// The LAN serving state: `state`, an active server's endpoint and credential
/// state, or a stopped one's reason. Nil fields are not written.
struct LanStatusPayload: Codable, Equatable, Sendable {
    let state: String
    var endpoint: String?
    var authentication: String?
    var reason: String?

    private enum CodingKeys: String, CodingKey {
        case state, endpoint, authentication, reason
    }

    /// Nil unless `state` is a JSON object whose `state` is `stopped`,
    /// `starting`, `active` (with a string endpoint and an authentication of
    /// `valid`, `expired` or `notObtained`), or `interrupted`, `blocked` or
    /// `failed` (with a string reason).
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        state = try container.decode(String.self, forKey: .state)
        switch state {
        case "stopped", "starting":
            break
        case "active":
            endpoint = try container.decode(String.self, forKey: .endpoint)
            let authentication = try container.decode(String.self, forKey: .authentication)
            guard ["valid", "expired", "notObtained"].contains(authentication) else {
                throw DecodingError.dataCorruptedError(forKey: .authentication, in: container,
                                                       debugDescription: "unknown authentication")
            }
            self.authentication = authentication
        case "interrupted", "blocked", "failed":
            reason = LanReasonCodes.filter(try container.decode(String.self, forKey: .reason))
        default:
            throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
        }
    }
}
