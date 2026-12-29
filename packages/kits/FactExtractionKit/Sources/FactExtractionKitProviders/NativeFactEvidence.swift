import FactExtractionKit
import Foundation

/// Model output supplies literal values only. Evidence and assertion semantics
/// require an independently matched clause in the original source; neither is
/// filled from a model default or a subject/object co-occurrence.
enum NativeFactEvidence {
    static func fields(_ predicate: String) -> (topic: String, subject: String, value: String) {
        switch predicate {
        case "birthday_on": ("birthdays", "person", "date")
        case "works_at": ("employment", "person", "employer")
        case "has_role": ("occupations", "person", "occupation")
        case "has_skill": ("skills", "person", "skill")
        case "prefers": ("preferences", "person", "preference")
        case "dislikes": ("dislikes", "person", "dislike")
        case "studies_at": ("schools", "person", "school")
        case "studies_subject": ("study_subjects", "person", "subject")
        case "lives_in": ("residences", "person", "place")
        case "has_pet": ("pets", "person", "pet")
        case "owns": ("possessions", "person", "possession")
        case "has_constraint": ("personal_constraints", "person", "constraint")
        case "event_on": (predicate, "event", "date")
        case "due_on": (predicate, "task", "date")
        default: (predicate, "person", FactShapeCatalog.datePredicates.contains(predicate) ? "date" : "value")
        }
    }

    struct SourceLine {
        let body: String
        let speaker: String?
        let start: Int
        let end: Int
    }
}
