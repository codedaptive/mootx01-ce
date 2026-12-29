// codechi:test rit
//! Drawer, hydration and lineage reads find the other spelling of an id.

use locus_kit::filter::HydrationLevel;
use persistence_kit::types::TypedValue;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, SECOND_UPPER, each_backend, lookup, plant_content, plant, set_column, strings, sorted, drawer_ids};

const LINEAGE: &str = "5c6d7e8f-9a0b-4c1d-8e2f-3a4b5c6d7e8f";

// MARK: - 1. Drawer reads

#[test]
fn drawer_reads_match_other_spelling() {
    each_backend("drawer_reads_match_other_spelling", |backend| {
        for (stored, other) in [(VECTOR_UPPER, VECTOR_LOWER), (VECTOR_LOWER, VECTOR_UPPER)] {
            let h = lookup(backend);
            let content = format!("held {stored}");
            plant_content(&h, stored, &content);
            let found = h.store.get_drawer(other).ok().flatten();
            assert_eq!(found.as_ref().map(|d| d.id.as_str()), Some(stored),
                       "{backend:?}, stored {stored}: the other spelling finds the row");
            assert_eq!(found.as_ref().map(|d| d.content.as_str()), Some(content.as_str()),
                       "{backend:?}, stored {stored}: the content is unchanged");
            let own = h.store.get_drawer(stored).ok().flatten();
            assert_eq!(own.map(|d| d.id), Some(stored.to_string()),
                       "{backend:?}, stored {stored}: its own spelling still finds the row");
        }
    });
}

/// Batch hydration finds a row stored in the other spelling at every hydration level,
/// with the stored id and the level's content semantics.
#[test]
fn drawer_hydration_reads_match_other_spelling() {
    each_backend("drawer_hydration_reads_match_other_spelling", |backend| {
        for level in [HydrationLevel::Full, HydrationLevel::Structured, HydrationLevel::BitmapOnly] {
            let h = lookup(backend);
            plant_content(&h, VECTOR_LOWER, "held");
            let found = h.store.get_drawers_at(&strings(&[VECTOR_UPPER]), level).unwrap_or_default();
            assert_eq!(drawer_ids(&found), strings(&[VECTOR_LOWER]),
                       "{backend:?} {level:?}: the upper request finds the lower row");
            let expected = if level == HydrationLevel::Full { "held" } else { "" };
            assert_eq!(found.first().map(|d| d.content.as_str()), Some(expected),
                       "{backend:?} {level:?}: content keeps the level's semantics");
        }
        let h = lookup(backend);
        plant_content(&h, VECTOR_LOWER, "held");
        let bare = h.store.get_drawers(&[VECTOR_UPPER]).unwrap_or_default();
        assert_eq!(drawer_ids(&bare), strings(&[VECTOR_LOWER]),
                   "{backend:?}: the bare batch read finds the lower row");
    });
}

/// `lineageChain(for:)` loads the first row by its other spelling and returns every row of the lineage.
#[test]
fn lineage_reads_match_other_spelling() {
    each_backend("lineage_reads_match_other_spelling", |backend| {
        let h = lookup(backend);
        plant(&h, VECTOR_LOWER);
        plant(&h, SECOND_UPPER);
        // Rust wrote the first lineage lowercase, Swift the second uppercase.
        set_column(&h, "drawers", "id", VECTOR_LOWER, "lineageID", TypedValue::Text(LINEAGE.to_lowercase()));
        set_column(&h, "drawers", "id", SECOND_UPPER, "lineageID", TypedValue::Text(LINEAGE.to_uppercase()));
        let mut chain = h.store.lineage_chain(VECTOR_UPPER).unwrap_or_default();
        chain.sort();
        assert_eq!(chain, sorted(&[VECTOR_LOWER, SECOND_UPPER]),
                   "{backend:?}: the upper request loads the lower row's lineage");
    });
}
