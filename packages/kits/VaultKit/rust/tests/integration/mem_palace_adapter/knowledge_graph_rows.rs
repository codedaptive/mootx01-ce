//! Knowledge-graph entities and triples map field for field.

use super::support::{fixture_notes, fm, note};
use vault_kit::{Block, FactIR, SourceRef};

// MARK: - Store 3: knowledge graph

#[test]
fn kg_entity_rows_name_type_properties_verbatim() {
    let notes = fixture_notes();
    let skippy = note("skippy", &notes);
    assert_eq!(skippy.kind, "kg_entity");
    assert_eq!(skippy.body, vec![Block::markdown("Skippy")]);
    assert_eq!(
        skippy.frontmatter,
        fm(&[
            ("name", "Skippy"),
            ("type", "agent"),
            ("properties", "{\"role\": \"ai\"}"),
            ("created_at", "2026-04-28 02:50:08"),
        ])
    );
    assert_eq!(skippy.path_components, vec!["knowledge_graph", "entities"]);
    assert_eq!(
        skippy.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-04-28T02:50:08.000Z")
    );
    assert!(skippy.facts.is_empty());
}

#[test]
fn kg_triple_rows_fact_ir_with_validity_window_confidence_provenance() {
    let notes = fixture_notes();
    let full = note("t_fleet_works_with_skippy_0001", &notes);
    assert_eq!(full.kind, "kg_triple");
    assert_eq!(full.body, vec![Block::markdown("fleet works_with skippy")]);
    assert_eq!(
        full.facts,
        vec![FactIR {
            subject: "fleet".to_owned(),
            predicate: "works_with".to_owned(),
            object: "skippy".to_owned(),
            valid_from: Some("2026-04-27".to_owned()),
            valid_to: None,
            confidence: Some(1.0),
        }]
    );
    assert_eq!(
        full.frontmatter,
        fm(&[
            ("source_closet", "closet_clarity_0004"),
            ("source_file", "notes/alpha.md"),
            ("source_drawer_id", "drawer_alpha_0001"),
            ("adapter_name", "general"),
            ("extracted_at", "2026-04-28 02:48:07"),
        ])
    );
    assert_eq!(full.source, Some(SourceRef::new("notes/alpha.md", "", None, None)));
    assert_eq!(full.path_components, vec!["knowledge_graph", "triples"]);
    assert_eq!(
        full.origin_date.as_ref().map(|d| d.iso8601.as_str()),
        Some("2026-04-28T02:48:07.000Z")
    );

    let minimal = note("t_minimal_0002", &notes);
    assert_eq!(minimal.body, vec![Block::markdown("skippy knows fleet")]);
    assert_eq!(
        minimal.facts,
        vec![FactIR {
            subject: "skippy".to_owned(),
            predicate: "knows".to_owned(),
            object: "fleet".to_owned(),
            valid_from: None,
            valid_to: None,
            confidence: Some(0.75),
        }]
    );
    assert!(minimal.frontmatter.is_empty());
    assert!(minimal.source.is_none());
    assert!(minimal.origin_date.is_none());
}
