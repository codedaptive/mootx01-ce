import Foundation

/// Shared canonical meaning for fact extraction providers.
///
/// The digest identifies the catalog source bytes (fact-shapes v1), and the Swift and Rust
/// catalogs carry the same definition and digest; a catalog edit must update both ports.
public enum FactShapeCatalog {
    public static let catalogID = "fact-shapes-development-v1"
    public static let version = 1
    public static let digest = "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec"

    public static let shapes: [FactShape] = [
        .init(id: "birthday", criterion: "A person has a birthday or birth date, including a corrected birthday.",
              predicates: ["birthday_on"], questionOperations: ["lookup", "list", "calendar_filter"],
              benchmarkFamilies: ["lme:single-session-user", "locomo:temporal", "convomem:user_evidence"]),
        .init(id: "anniversary", criterion: "A wedding, partnership or other named anniversary has a date.",
              predicates: ["anniversary_on", "married_on"], questionOperations: ["lookup", "list", "calendar_filter"],
              benchmarkFamilies: ["lme:temporal-reasoning", "locomo:multi-answer"]),
        .init(id: "relationship", criterion: "A person has a family, partner, friend or pet relationship.",
              predicates: ["related_to", "partner_of", "has_pet"], questionOperations: ["lookup", "list", "join"],
              benchmarkFamilies: ["lme:multi-session", "locomo:multi-answer", "convomem:implicit_connection_evidence"]),
        .init(id: "work", criterion: "Employment, job role, employer, professional skill or work affiliation is stated.",
              predicates: ["works_at", "has_role", "has_skill"], questionOperations: ["lookup", "latest", "change", "join"],
              benchmarkFamilies: ["lme:knowledge-update", "convomem:changing_evidence", "membench:effectiveness"]),
        .init(id: "education", criterion: "School, course, qualification or study activity is stated.",
              predicates: ["studies_at", "studies_subject", "has_qualification"], questionOperations: ["lookup", "list", "latest"],
              benchmarkFamilies: ["lme:single-session-user", "membench:effectiveness"]),
        .init(id: "location", criterion: "A person lives, lived or is moving to a named place.",
              predicates: ["lives_in", "moved_to"], questionOperations: ["lookup", "latest", "change", "date_filter"],
              benchmarkFamilies: ["lme:knowledge-update", "lme:temporal-reasoning", "convomem:changing_evidence"]),
        .init(id: "preference", criterion: "A personal preference, dislike, habit or enduring interest is stated.",
              predicates: ["prefers", "dislikes", "regularly_does"], questionOperations: ["lookup", "list", "latest"],
              benchmarkFamilies: ["lme:single-session-preference", "convomem:preference_evidence"]),
        .init(id: "constraint", criterion: "A personal dietary, health, accessibility or practical constraint is stated.",
              predicates: ["has_constraint"], questionOperations: ["lookup", "list", "join"],
              benchmarkFamilies: ["lme:single-session-user", "convomem:user_evidence"]),
        .init(id: "event", criterion: "A specific trip, visit, meeting, celebration or experience happened at a time or place.",
              predicates: ["attended_event", "visited_place", "event_on"], questionOperations: ["lookup", "list", "count", "date_filter", "join"],
              benchmarkFamilies: ["lme:multi-session", "lme:temporal-reasoning", "locomo:temporal"]),
        .init(id: "commitment", criterion: "A plan, appointment, deadline, intention or obligation is stated.",
              predicates: ["plans_to", "has_appointment", "due_on"], questionOperations: ["lookup", "list", "date_filter", "latest"],
              benchmarkFamilies: ["lme:temporal-reasoning", "convomem:changing_evidence", "membench:effectiveness"]),
        .init(id: "possession", criterion: "Ownership, purchase, subscription or acquisition of an item is stated.",
              predicates: ["owns", "purchased", "subscribes_to"], questionOperations: ["lookup", "list", "count", "latest"],
              benchmarkFamilies: ["lme:single-session-user", "membench:effectiveness"]),
        .init(id: "project", criterion: "A named project, goal, achievement or its current status is stated.",
              predicates: ["working_on", "has_goal", "achieved"], questionOperations: ["lookup", "latest", "change", "join"],
              benchmarkFamilies: ["lme:multi-session", "convomem:changing_evidence"]),
        .init(id: "assistant_info", criterion: "An assistant provided a concrete recommendation, instruction or factual answer worth recalling.",
              predicates: ["recommended", "instructed"], questionOperations: ["lookup", "list", "join"],
              benchmarkFamilies: ["lme:single-session-assistant", "convomem:assistant_facts_evidence"]),
        .init(id: "other", criterion: "Other specific information about a person or their history may be useful to remember.",
              predicates: ["other_fact"], questionOperations: ["lookup", "join"],
              benchmarkFamilies: ["lme:abstention", "convomem:abstention_evidence", "membench:capacity"]),
    ]

    private static let byID = Dictionary(uniqueKeysWithValues: shapes.map { ($0.id, $0) })
    private static let byPredicate = Dictionary(uniqueKeysWithValues:
        shapes.flatMap { shape in shape.predicates.map { ($0, shape) } })

    public static func shape(id: String) -> FactShape? { byID[id] }
    public static func shape(forPredicate predicate: String) -> FactShape? { byPredicate[predicate] }
    public static func contains(shapeID: String, predicateID: String) -> Bool {
        byID[shapeID]?.predicates.contains(predicateID) == true
    }

    /// Predicates whose object field has a calendar-date value.
    public static let datePredicates: Set<String> = [
        "birthday_on", "anniversary_on", "married_on", "event_on", "due_on",
    ]
}
