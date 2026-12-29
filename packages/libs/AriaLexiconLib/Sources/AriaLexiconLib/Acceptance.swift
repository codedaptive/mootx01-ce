// Acceptance.swift
//
// Which verbs each storage shape accepts (architecture spec section 7.2).
// Each shape is a facet of the drawer or a product of a verb, not a
// competing noun.

/// The verb-noun acceptance matrix.
public enum Acceptance {

    /// The verbs a shape accepts. A vector accepts none: the substrate
    /// manages it, and no verb addresses it directly. Returns a `Set`
    /// because membership is the contract; no order is implied.
    public static func verbs(for noun: Noun) -> Set<Verb> {
        switch noun {
        case .drawer:
            return [.capture, .reanchor, .mutate, .withdraw, .expunge, .recall]
        case .tunnel:
            return [.capture, .mutate, .withdraw, .expunge, .recall]
        case .kgFact:
            return [.mutate, .withdraw, .expunge, .recall]
        case .vector:
            return []
        case .diaryEntry:
            return [.recall]
        case .proposal:
            return [.propose, .mutate, .withdraw, .expunge, .recall]
        case .association:
            return [.associate, .mutate, .expunge, .recall]
        case .learnedReference:
            return [.learn, .mutate, .withdraw, .expunge, .recall]
        }
    }

    /// Whether a shape accepts a verb.
    public static func accepts(_ noun: Noun, _ verb: Verb) -> Bool {
        verbs(for: noun).contains(verb)
    }
}
