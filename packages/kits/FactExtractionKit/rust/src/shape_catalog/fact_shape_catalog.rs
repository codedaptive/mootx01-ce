use super::FactShape;

pub struct FactShapeCatalog;

impl FactShapeCatalog {
    pub const CATALOG_ID: &'static str = "fact-shapes-development-v1";
    pub const VERSION: u32 = 1;
    pub const DIGEST: &'static str = "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec";

    pub const SHAPES: &'static [FactShape] = &[
        FactShape { id: "birthday", criterion: "A person has a birthday or birth date, including a corrected birthday.", predicates: &["birthday_on"], question_operations: &["lookup", "list", "calendar_filter"], benchmark_families: &["lme:single-session-user", "locomo:temporal", "convomem:user_evidence"] },
        FactShape { id: "anniversary", criterion: "A wedding, partnership or other named anniversary has a date.", predicates: &["anniversary_on", "married_on"], question_operations: &["lookup", "list", "calendar_filter"], benchmark_families: &["lme:temporal-reasoning", "locomo:multi-answer"] },
        FactShape { id: "relationship", criterion: "A person has a family, partner, friend or pet relationship.", predicates: &["related_to", "partner_of", "has_pet"], question_operations: &["lookup", "list", "join"], benchmark_families: &["lme:multi-session", "locomo:multi-answer", "convomem:implicit_connection_evidence"] },
        FactShape { id: "work", criterion: "Employment, job role, employer, professional skill or work affiliation is stated.", predicates: &["works_at", "has_role", "has_skill"], question_operations: &["lookup", "latest", "change", "join"], benchmark_families: &["lme:knowledge-update", "convomem:changing_evidence", "membench:effectiveness"] },
        FactShape { id: "education", criterion: "School, course, qualification or study activity is stated.", predicates: &["studies_at", "studies_subject", "has_qualification"], question_operations: &["lookup", "list", "latest"], benchmark_families: &["lme:single-session-user", "membench:effectiveness"] },
        FactShape { id: "location", criterion: "A person lives, lived or is moving to a named place.", predicates: &["lives_in", "moved_to"], question_operations: &["lookup", "latest", "change", "date_filter"], benchmark_families: &["lme:knowledge-update", "lme:temporal-reasoning", "convomem:changing_evidence"] },
        FactShape { id: "preference", criterion: "A personal preference, dislike, habit or enduring interest is stated.", predicates: &["prefers", "dislikes", "regularly_does"], question_operations: &["lookup", "list", "latest"], benchmark_families: &["lme:single-session-preference", "convomem:preference_evidence"] },
        FactShape { id: "constraint", criterion: "A personal dietary, health, accessibility or practical constraint is stated.", predicates: &["has_constraint"], question_operations: &["lookup", "list", "join"], benchmark_families: &["lme:single-session-user", "convomem:user_evidence"] },
        FactShape { id: "event", criterion: "A specific trip, visit, meeting, celebration or experience happened at a time or place.", predicates: &["attended_event", "visited_place", "event_on"], question_operations: &["lookup", "list", "count", "date_filter", "join"], benchmark_families: &["lme:multi-session", "lme:temporal-reasoning", "locomo:temporal"] },
        FactShape { id: "commitment", criterion: "A plan, appointment, deadline, intention or obligation is stated.", predicates: &["plans_to", "has_appointment", "due_on"], question_operations: &["lookup", "list", "date_filter", "latest"], benchmark_families: &["lme:temporal-reasoning", "convomem:changing_evidence", "membench:effectiveness"] },
        FactShape { id: "possession", criterion: "Ownership, purchase, subscription or acquisition of an item is stated.", predicates: &["owns", "purchased", "subscribes_to"], question_operations: &["lookup", "list", "count", "latest"], benchmark_families: &["lme:single-session-user", "membench:effectiveness"] },
        FactShape { id: "project", criterion: "A named project, goal, achievement or its current status is stated.", predicates: &["working_on", "has_goal", "achieved"], question_operations: &["lookup", "latest", "change", "join"], benchmark_families: &["lme:multi-session", "convomem:changing_evidence"] },
        FactShape { id: "assistant_info", criterion: "An assistant provided a concrete recommendation, instruction or factual answer worth recalling.", predicates: &["recommended", "instructed"], question_operations: &["lookup", "list", "join"], benchmark_families: &["lme:single-session-assistant", "convomem:assistant_facts_evidence"] },
        FactShape { id: "other", criterion: "Other specific information about a person or their history may be useful to remember.", predicates: &["other_fact"], question_operations: &["lookup", "join"], benchmark_families: &["lme:abstention", "convomem:abstention_evidence", "membench:capacity"] },
    ];

    pub fn shape(id: &str) -> Option<&'static FactShape> {
        Self::SHAPES.iter().find(|shape| shape.id == id)
    }

    pub fn shape_for_predicate(predicate: &str) -> Option<&'static FactShape> {
        Self::SHAPES.iter().find(|shape| shape.predicates.contains(&predicate))
    }

    pub fn contains(shape_id: &str, predicate_id: &str) -> bool {
        Self::shape(shape_id).is_some_and(|shape| shape.predicates.contains(&predicate_id))
    }

    pub fn is_date_predicate(predicate: &str) -> bool {
        matches!(predicate, "birthday_on" | "anniversary_on" | "married_on" | "event_on" | "due_on")
    }
}
