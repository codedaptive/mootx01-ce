// codechi:test zit
//! Estate batch reads keep the caller's spelling priority.

use locus_kit::filter::HydrationLevel;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, BACKENDS, lookup, plant_content, strings, drawer_ids, Checks};

/// The Estate's batch read keeps the caller's spelling priority. An uppercase request finds the
/// lowercase-stored row. With both copies, the caller's order and repeats are kept, and each request takes
/// its exact copy first, then the uppercase copy, then the lowercase, whichever copy was inserted first.
#[test]
fn estate_batch_preserves_caller_spelling_priority() {
    let mut checks = Checks::default();
    for backend in BACKENDS {
        let h = lookup(backend);
        plant_content(&h, VECTOR_LOWER, "lower body");
        let found = h.estate.get_drawers(&[VECTOR_UPPER]).unwrap_or_default();
        checks.check(drawer_ids(&found) == strings(&[VECTOR_LOWER]),
                     format!("{backend:?}: the upper request finds the lowercase-stored row"));
        for upper_first in [true, false] {
            let h = lookup(backend);
            if upper_first {
                plant_content(&h, VECTOR_UPPER, "upper body");
                plant_content(&h, VECTOR_LOWER, "lower body");
            } else {
                plant_content(&h, VECTOR_LOWER, "lower body");
                plant_content(&h, VECTOR_UPPER, "upper body");
            }
            let got = h.estate.get_drawers(&[VECTOR_LOWER, VECTOR_UPPER, VECTOR_LOWER]).unwrap_or_default();
            let contents: Vec<String> = got.iter().map(|d| d.content.clone()).collect();
            checks.check(contents == strings(&["lower body", "upper body", "lower body"]),
                         format!("{backend:?}, upper inserted first {upper_first}: the caller's order and repeats, each exact copy first"));
        }
    }
    checks.finish("estate_batch_preserves_caller_spelling_priority");
}

/// The store's single-id batch read returns the exact copy first, for either caller spelling when both are stored.
#[test]
fn singleton_batch_prefers_exact_physical_copy() {
    let mut checks = Checks::default();
    for backend in BACKENDS {
        let h = lookup(backend);
        plant_content(&h, VECTOR_UPPER, "upper body");
        plant_content(&h, VECTOR_LOWER, "lower body");
        for (requested, want) in [(VECTOR_LOWER, "lower body"), (VECTOR_UPPER, "upper body")] {
            let got = h.store.get_drawers_at(&strings(&[requested]), HydrationLevel::Full).unwrap_or_default();
            checks.check(got.first().map(|d| d.content.as_str()) == Some(want),
                         format!("{backend:?}, request {requested}: the first row is the exact copy"));
        }
    }
    checks.finish("singleton_batch_prefers_exact_physical_copy");
}
