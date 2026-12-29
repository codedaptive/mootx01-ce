// codechi:test zut
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatVersion};
use genius_locus_kit_migrations::MigrationChainError;

#[test]
fn estate_format_error_conversion_preserves_display_text() {
    let rows = [
        (EstateFormatError::Storage("disk gone".into()),
         "estate format storage failure: disk gone",
         "estate-format store: estate format storage failure: disk gone"),
        (EstateFormatError::Unsupported { found: EstateFormatVersion::V1_9, current: EstateFormatVersion::V1_10 },
         "estate format 1.9 is not directly supported by GLK 1.10",
         "estate-format store: estate format 1.9 is not directly supported by GLK 1.10"),
    ];
    let mut failures = Vec::new();
    for (input, reason, display) in rows {
        let actual = MigrationChainError::from(input);
        if actual != MigrationChainError::Storage(reason.into()) || actual.to_string() != display {
            failures.push(format!("expected {reason:?} and {display:?}, got {actual:?} and {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
