// ReviewOffer.swift
//
// What one review session offered: its id, its action ids, and each duplicate
// group's choice ids. The review POST routes accept only ids an offer holds,
// so a request cannot name an action or choice the daemon did not offer.

/// The ids one session offered.
struct ReviewOffer: Equatable, Sendable {
    let sessionId: String
    private let actionIds: Set<String>
    private let choiceIdsByGroup: [String: Set<String>]

    /// The ids `session` offered.
    init(session: ReviewSessionPayload) {
        sessionId = session.id
        actionIds = Set(session.actions.map(\.id))
        choiceIdsByGroup = Dictionary(session.duplicateGroups.map { ($0.id, Set($0.choices.map(\.id))) },
                                      uniquingKeysWith: { $0.union($1) })
    }

    /// Whether the session offered action `id`.
    func offersAction(_ id: String) -> Bool {
        actionIds.contains(id)
    }

    /// Whether the session offered choice `id` in duplicate group `groupId`.
    func offersChoice(_ id: String, inGroup groupId: String) -> Bool {
        choiceIdsByGroup[groupId]?.contains(id) == true
    }
}
