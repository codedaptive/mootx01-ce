// Completeness check of the fixture parity list against the crate itself. It reads
// every real source file under rust/src, hence integration.

use std::path::Path;

use crate::fixture_parity_list_scan::{declared_consts, duplicate_consts, gaps, rust_sources};
use crate::fixture_parity_table::listed_names;

#[test]
fn every_declared_constant_is_listed_and_every_listed_name_is_declared() {
    let sources = rust_sources(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")));
    let declared = declared_consts(&sources);
    let listed = listed_names();
    let duplicates = duplicate_consts(&sources);

    assert!(!declared.is_empty(), "no public constants found in Rust sources");
    assert!(!listed.is_empty(), "fixture parity list has no names");
    let (unlisted, undeclared) = gaps(&declared, &listed);
    assert!(unlisted.is_empty(), "public constants missing from fixture parity list: {unlisted:?}");
    assert!(undeclared.is_empty(), "fixture parity names not declared as public constants: {undeclared:?}");
    assert!(duplicates.is_empty(), "public constant names declared more than once: {duplicates:?}");
}
