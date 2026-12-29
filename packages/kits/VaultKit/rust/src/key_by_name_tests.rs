// codechi:test zit
use std::collections::HashMap;

use crate::{key_by_name::key_by_name, NoteIR};

fn note(key: &str) -> NoteIR {
    NoteIR::new(key, vec![], HashMap::new(), vec![], vec![], "", None, None)
}

#[test]
fn first_in_input_order_wins_over_alphabetical_order() {
    let notes = [note("Zeta/Note"), note("Alpha/Note")];

    assert_eq!(key_by_name(&notes), HashMap::from([
        ("Note".to_owned(), "Zeta/Note".to_owned()),
    ]));
}

#[test]
fn root_level_key_maps_to_itself() {
    assert_eq!(key_by_name(&[note("Root")]), HashMap::from([
        ("Root".to_owned(), "Root".to_owned()),
    ]));
}

#[test]
fn distinct_names_each_map_to_their_full_key() {
    let notes = [note("Zeta/First"), note("Alpha/Second")];

    assert_eq!(key_by_name(&notes), HashMap::from([
        ("First".to_owned(), "Zeta/First".to_owned()),
        ("Second".to_owned(), "Alpha/Second".to_owned()),
    ]));
}
