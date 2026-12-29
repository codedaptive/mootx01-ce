// ObsidianAuthorizationPayload.swift
//
// The body of `GET /api/lane/obsidian/authorization`: the daemon's
// `ObsidianAuthorization`, read from the whole `structuredContent` of
// `moot_community_obsidian_authorization`. The daemon's `vaultURL` is a path,
// so it is never read and never reaches the page (MOOT_MGR_SPEC §17.5); a
// reason passes through `ObsidianReasonCodes.filter`.

import Foundation

/// The vault authorization state, the vault's display name and a renewal's
/// reason. Nil fields are not written.
struct ObsidianAuthorizationPayload: Codable, Equatable, Sendable {
    let state: String
    var displayName: String?
    var reason: String?

    private enum CodingKeys: String, CodingKey {
        case state, displayName, reason
    }

    /// Nil unless `state` is a JSON object whose `state` is `missing`, `valid`
    /// (with a string display name) or `needsRenewal` (with a string display
    /// name and reason).
    init?(state: Data) {
        guard let payload = try? JSONDecoder().decode(Self.self, from: state) else { return nil }
        self = payload
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        state = try container.decode(String.self, forKey: .state)
        switch state {
        case "missing":
            break
        case "valid":
            displayName = try container.decode(String.self, forKey: .displayName)
        case "needsRenewal":
            displayName = try container.decode(String.self, forKey: .displayName)
            reason = ObsidianReasonCodes.filter(try container.decode(String.self, forKey: .reason))
        default:
            throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
        }
    }
}
