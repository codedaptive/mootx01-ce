// codechi:test rit
use fact_extraction_kit::FactShapeCatalog;
use serde_json::Value;
use std::collections::BTreeSet;

// Persisted selections keep their choice IDs; refined targets must only name
// predicates supported by their canonical family, with explicit extraction meaning.
#[test]
fn focused_bank_preserves_ids_and_routes_to_compatible_semantic_contracts() {
    let bank: Value = serde_json::from_str(include_str!("../src/focused_template_questions.json")).unwrap();
    assert_eq!(bank["id"], "focused-fact-routing-v3");
    assert_eq!(bank["version"], 3);
    let choices = bank["groups"].as_array().unwrap().iter()
        .flat_map(|group| group["choices"].as_array().unwrap()).collect::<Vec<_>>();
    let expected: BTreeSet<_> = "accessibility_need,achievement,age,allergy,amount,appointment,appointment_commitment,availability_limit,birthday,budget,budget_limit,certification,colleague,communication_preference,competition,completed_trip,concert,conference,contact,count,course,current_employer,current_residence,current_state,daily_routine,decision_reason,degree,dietary_restriction,dinner,dislikes,duration,education_goal,emotional_response,entertainment_preference,event_cancelled,event_completed,event_rescheduled,event_scheduled,exercise_activity,explanation,family_relationship,fitness_measure,follow_up,food_preference,former_employer,former_residence,former_state,frequency,frequent_place,friendship,general_preference,gift,graduation,health_condition,hobby,holiday,hometown,identifier,item_location,item_problem,item_specification,job_end,job_role,job_start,language,lost_item,lunch,medical_visit,meeting,membership,nationality,negated_claim,occupation_identity,other_anniversary,owned_item,party,person_name,personal_experience,pet,planned_trip,preference_change,prefers_over,procedure,project_abandoned,project_completed,project_deadline,project_decision,project_dependency,project_goal,project_obstacle,project_progress,promise,purchase,purchase_plan,recommendation,recovery_milestone,recurring_schedule,relationship_change,relative_comparison,relocation,replacement,resource_link,romantic_relationship,routine_preference,sale,school,shopping_preference,study_subject,subscription,suggested_wording,task_deadline,travel_booking,travel_dates,travel_destination,treatment,uncertain_claim,venue_details,visited_place,wedding,wedding_anniversary,work_responsibility,workplace_location".split(',').collect();
    let actual: BTreeSet<_> = choices.iter().map(|choice| choice["template_id"].as_str().unwrap()).collect();
    assert_eq!(choices.len(), 123);
    let mut expected = expected;
    expected.insert("explicit_skill");
    assert_eq!(actual, expected);
    for choice in &choices {
        assert_eq!(choice["id"], choice["template_id"]);
        assert!(!choice["extraction_instruction"].as_str().unwrap().trim().is_empty());
        let shape = FactShapeCatalog::shape(choice["shape_id"].as_str().unwrap()).unwrap();
        let predicates = choice["predicate_ids"].as_array().unwrap();
        assert!(!predicates.is_empty());
        for predicate in predicates {
            assert!(shape.predicates.contains(&predicate.as_str().unwrap()), "{}: {}", choice["id"], predicate);
        }
        let fallbacks = choice["fallback_predicate_ids"].as_array().unwrap();
        if choice["shape_id"] == "other" {
            assert!(fallbacks.is_empty(), "generic facts cannot recursively fall back");
        } else {
            assert_eq!(fallbacks.as_slice(), &[Value::String("other_fact".into())]);
            assert!(choice["extraction_instruction"].as_str().unwrap().contains("Do not duplicate"));
        }
        for fallback in fallbacks {
            let id = fallback.as_str().unwrap();
            assert!(!predicates.iter().any(|primary| primary.as_str() == Some(id)));
            assert!(FactShapeCatalog::SHAPES.iter().any(|family| family.predicates.contains(&id)));
        }
    }
    // related_to intentionally has no focused path: two values cannot preserve
    // both relationship type and the other endpoint. Complete other_fact retains it.
    let authorized: BTreeSet<&str> = choices.iter().flat_map(|choice|
        choice["predicate_ids"].as_array().unwrap().iter()
            .chain(choice["fallback_predicate_ids"].as_array().unwrap())
            .map(|value| value.as_str().unwrap())).collect();
    let expected_predicates: BTreeSet<&str> = FactShapeCatalog::SHAPES.iter()
        .flat_map(|shape| shape.predicates.iter().copied())
        .filter(|predicate| *predicate != "related_to").collect();
    assert_eq!(authorized, expected_predicates);
    for (id, family, predicate) in [
        ("health_condition", "other", "other_fact"),
        ("treatment", "other", "other_fact"),
        ("recovery_milestone", "other", "other_fact"),
        ("hometown", "other", "other_fact"),
        ("degree", "education", "has_qualification"),
        ("certification", "education", "has_qualification"),
        ("wedding", "anniversary", "married_on"),
        ("explicit_skill", "work", "has_skill"),
        ("family_relationship", "other", "other_fact"),
        ("visited_place", "event", "visited_place"),
        ("project_deadline", "commitment", "due_on"),
        ("pet", "relationship", "has_pet"),
        ("birthday", "birthday", "birthday_on"),
        ("current_employer", "work", "works_at"),
        ("current_residence", "location", "lives_in"),
        ("job_role", "work", "has_role"),
    ] {
        let choice = choices.iter().find(|choice| choice["id"] == id).unwrap();
        assert_eq!(choice["shape_id"], family, "{id}");
        assert!(choice["predicate_ids"].as_array().unwrap().iter().any(|value| value == predicate), "{id}");
    }
}
