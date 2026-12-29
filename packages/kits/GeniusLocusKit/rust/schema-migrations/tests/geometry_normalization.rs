mod concurrent;
mod key_backed_skip_and_mode;
mod normalization;
mod refusals;
mod support;

#[test]
fn normalization_requires_admission_even_for_an_empty_path() {
    use genius_locus_kit_migrations::{run_geometry_normalization, GeometryNormalizationError};

    let error = run_geometry_normalization(std::path::Path::new(""), None).unwrap_err();
    assert!(matches!(error, GeometryNormalizationError::NotAdmitted(_)));
    assert_eq!(error.to_string(), "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade");
}
