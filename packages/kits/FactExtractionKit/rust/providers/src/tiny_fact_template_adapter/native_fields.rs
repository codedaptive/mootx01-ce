pub(crate) fn native_fields(predicate: &str) -> (&str, &str, &str) {
    match predicate {
        "birthday_on" => ("birthdays","person","date"), "works_at" => ("employment","person","employer"),
        "has_role" => ("occupations","person","occupation"), "has_skill" => ("skills","person","skill"),
        "prefers" => ("preferences","person","preference"), "dislikes" => ("dislikes","person","dislike"),
        "studies_at" => ("schools","person","school"), "studies_subject" => ("study_subjects","person","subject"),
        "lives_in" => ("residences","person","place"), "has_pet" => ("pets","person","pet"),
        "owns" => ("possessions","person","possession"),
        "has_constraint" => ("personal_constraints","person","constraint"), "event_on" => (predicate,"event","date"),
        "due_on" => (predicate,"task","date"), "anniversary_on" | "married_on" => (predicate,"person","date"),
        "partner_of" => (predicate,"person","partner_name"), "related_to" => (predicate,"person","relative_name"),
        "has_qualification" => (predicate,"person","qualification"), "moved_to" => (predicate,"person","destination"),
        "regularly_does" => (predicate,"person","habit"), "attended_event" => (predicate,"person","event"),
        "visited_place" => (predicate,"person","place"), "plans_to" => (predicate,"person","plan"),
        "has_appointment" => (predicate,"person","appointment"), "purchased" => (predicate,"person","item"),
        "subscribes_to" => (predicate,"person","subscription"), "working_on" => (predicate,"person","project"),
        "has_goal" => (predicate,"person","goal"), "achieved" => (predicate,"person","achievement"),
        "recommended" => (predicate,"person","recommendation"), "instructed" => (predicate,"person","instruction"),
        "other_fact" => (predicate,"person","fact"),
        _ => (predicate,"person","value"),
    }
}
