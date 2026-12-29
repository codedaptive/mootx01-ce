//! A bulk import into an estate with no Corpus enqueues nothing for encode.

use std::sync::{Arc, Mutex};

use super::support::{bridge, open_one, seed_vault, NOW};


#[test]
fn bulk_import_enqueued_for_encode_is_zero_without_corpus() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = seed_vault("encode-enqueue");

    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import must succeed even without a Corpus");

    assert_eq!(report.drawers_written, 1, "one note must be written");
    assert_eq!(
        report.enqueued_for_encode, 0,
        "no Corpus → enqueued_for_encode must be 0 (not an error)"
    );
}
