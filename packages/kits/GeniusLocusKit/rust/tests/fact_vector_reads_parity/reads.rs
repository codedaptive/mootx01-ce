// codechi:test zut
// One golden pin per fact read, and the batch read against the single read.

use super::support::{check, check_as};

#[test]
fn facts_nearest_matches_fixture() {
    check("fact_vector_nearest_fixture.json");
}

#[test]
fn facts_matching_text_matches_fixture() {
    check("fact_vector_lexical_fixture.json");
}

#[test]
fn memories_for_fact_matches_fixture() {
    check("fact_vector_memories_for_fact_fixture.json");
}

#[test]
fn memories_for_facts_equals_memories_for_fact_on_fixture() {
    check_as("fact_vector_memories_for_fact_fixture.json", Some("memories_for_facts_parity"));
}

#[test]
fn facts_for_memory_matches_fixture() {
    check("fact_vector_facts_for_memory_fixture.json");
}

#[test]
fn facts_like_fact_matches_fixture() {
    check("fact_vector_facts_like_fact_fixture.json");
}
