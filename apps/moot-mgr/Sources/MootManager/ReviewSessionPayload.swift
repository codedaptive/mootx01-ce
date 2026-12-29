// ReviewSessionPayload.swift
//
// One review session (`ReviewSession` in the Community contract). Its sections
// carry record text; its actions and duplicate groups carry the ids the review
// POST routes accept. The daemon's `sourceEstateState` is never read or
// written, and every other key is dropped.

/// A session: id, kind, when it was generated, its sections, actions,
/// duplicate groups and completion status.
struct ReviewSessionPayload: Codable, Equatable, Sendable {
    let id: String
    let kind: String
    let generatedAt: String
    let sections: [ReviewSectionPayload]
    let actions: [ReviewActionItemPayload]
    let duplicateGroups: [DuplicateGroupPayload]
    let completionStatus: ReviewCompletionStatusPayload

    private enum WireKeys: String, CodingKey {
        case id, kind, generatedAt, sections, actions, duplicateGroups, completionStatus
    }

    /// Fails unless every field reads and `kind` is a review kind.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        id = try container.decode(String.self, forKey: .id)
        kind = try container.decode(String.self, forKey: .kind)
        guard ReviewKindArguments.kinds.contains(kind) else {
            throw DecodingError.dataCorruptedError(forKey: .kind, in: container, debugDescription: "unknown kind")
        }
        generatedAt = try container.decode(String.self, forKey: .generatedAt)
        sections = try container.decode([ReviewSectionPayload].self, forKey: .sections)
        actions = try container.decode([ReviewActionItemPayload].self, forKey: .actions)
        duplicateGroups = try container.decode([DuplicateGroupPayload].self, forKey: .duplicateGroups)
        completionStatus = try container.decode(ReviewCompletionStatusPayload.self, forKey: .completionStatus)
    }
}
