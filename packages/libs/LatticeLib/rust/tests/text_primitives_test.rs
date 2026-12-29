// codechi:test zit
// Pins non-Latin case folding with the Swift twin normalizeFoldsNonLatinCase
// in Tests/LatticeLibTests/TextPrimitivesTests.swift.

use lattice_lib::normalizer::normalize;

#[test]
fn normalize_folds_non_latin_case() {
    assert_eq!(normalize("МИР"), "мир");
}
