// codechi:test zut
//! The projection sections: trailer, entity_non_name and source_occurrences.

use super::projection_checks::{check_projection, check_source_occurrences};
use super::support::{cases, load_sections, run_section};

/// trailer: `distiller::project_intent_trailer` on every (source, trailer) case.
#[test]
fn g16_trailer() {
    let sections = load_sections();
    run_section("trailer", &cases(sections, "trailer"), check_projection);
}

/// entity_non_name: `distiller::project_intent_trailer` on the entity cases that hinge on the
/// non-name predicate.
#[test]
fn g16_entity_non_name() {
    let sections = load_sections();
    run_section(
        "entity_non_name",
        &cases(sections, "entity_non_name"),
        check_projection,
    );
}

/// source_occurrences: the anchoring decision of `distiller::project_intent_trailer`. Spans are
/// not checked, because no public function returns them.
#[test]
fn g16_source_occurrences() {
    let sections = load_sections();
    run_section(
        "source_occurrences",
        &cases(sections, "source_occurrences"),
        check_source_occurrences,
    );
}
