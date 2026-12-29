// codechi:test zit
use std::collections::HashMap;
use crate::note_ir::NoteIR;
use crate::resident::marked_survivors::marked_survivors;
use serde::Deserialize;

#[derive(Deserialize)]
struct Vectors { cases: Vec<Case> }
#[derive(Deserialize)]
struct Case {
    name: String,
    frontmatter: HashMap<String, String>,
    accepted: bool,
}

fn note(key: &str, frontmatter: HashMap<String, String>) -> NoteIR {
    NoteIR::new(key, vec![], frontmatter, vec![], vec![], "", None, None)
}

#[test]
fn inbound_screen_matches_shared_vectors() {
    let data = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/VaultKitTests/Fixtures/resident/inbound_screen.json"));
    let vectors: Vectors = serde_json::from_str(data).unwrap();
    for case in vectors.cases {
        let input = note(&case.name, case.frontmatter);
        let survivors = marked_survivors(&[input.clone()]);
        assert_eq!(!survivors.is_empty(), case.accepted, "{}", case.name);
        if case.accepted {
            assert_eq!(survivors, vec![input], "{}", case.name);
        }
    }
}

#[test]
fn surviving_notes_keep_input_order() {
    let first = note("first", HashMap::new());
    let rejected = note("rejected", HashMap::from([("sensitivity".into(), "secret".into())]));
    let second = note("second", HashMap::from([("exportability".into(), "public".into())]));
    let last = note("last", HashMap::new());
    assert_eq!(marked_survivors(&[first.clone(), rejected, second.clone(), last.clone()]), vec![first, second, last]);
}
