// DuplicateGroupPayload.swift
//
// One duplicate group of a review session (`DuplicateGroup` in the Community
// contract). The daemon's `recordIDs` is read; `recordIds` is written. Every
// other key is dropped.

/// A group's id, why its records look alike, their ids, and its choices.
struct DuplicateGroupPayload: Codable, Equatable, Sendable {
    let id: String
    let reason: String
    let recordIds: [String]
    let choices: [DuplicateChoicePayload]

    private enum WireKeys: String, CodingKey {
        case id, reason, recordIDs, choices
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        id = try container.decode(String.self, forKey: .id)
        reason = try container.decode(String.self, forKey: .reason)
        recordIds = try container.decode([String].self, forKey: .recordIDs)
        choices = try container.decode([DuplicateChoicePayload].self, forKey: .choices)
    }
}
