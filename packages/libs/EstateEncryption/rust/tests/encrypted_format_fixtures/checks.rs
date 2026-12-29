//! The eight checks G1 to G8. Each takes one case; `gate_cases!` in the parent module
//! turns it into four tests.

use super::support::*;
use estate_encryption::{
    all_table_counts, assert_integrity, detect_estate_file_state, open_raw, schema_objects,
    verify_encrypted_copy, EstateFileState, MigrationError,
};

/// G1: the header is not the plaintext magic, and the classifier reads the file as ciphertext.
pub(super) fn check_header(case: Case) {
    let scratch = case_scratch("g1", case);
    let copy = case.temp_copy(&scratch);
    let bytes = std::fs::read(&copy).expect("read the copy");
    assert!(bytes.len() >= PLAINTEXT_MAGIC.len(), "{}: shorter than the header", case.name());
    assert_ne!(
        &bytes[..PLAINTEXT_MAGIC.len()],
        &PLAINTEXT_MAGIC[..],
        "{}: the header is the plaintext magic",
        case.name()
    );
    assert_eq!(
        detect_estate_file_state(&copy),
        EstateFileState::Ciphertext,
        "{}: the classifier does not read ciphertext",
        case.name()
    );
}

/// G2: `assert_integrity` with the fixture key passes.
pub(super) fn check_integrity(case: Case) {
    let scratch = case_scratch("g2", case);
    let copy = case.temp_copy(&scratch);
    let key = read_key();
    if let Err(e) = assert_integrity(&copy, Some(&key[..])) {
        panic!("{}: assert_integrity refused the fixture: {e}", case.name());
    }
}

/// G3: `verify_encrypted_copy`, with the source built from `source.sql` as the original, returns
/// the expected counts.
pub(super) fn check_verify_counts(case: Case) {
    let scratch = case_scratch("g3", case);
    let source = build_source(scratch.path(), "source.sqlite");
    let copy = case.temp_copy(&scratch);
    let key = read_key();
    let counts = verify_encrypted_copy(&source, &copy, &key)
        .unwrap_or_else(|e| panic!("{}: verify_encrypted_copy refused: {e}", case.name()));
    assert_eq!(counts, EXPECTED_COUNTS, "{}: the verified counts", case.name());
}

/// G4: the table counts of the fixture equal those of the source and the expected map, and the
/// schema objects of both equal the expected list.
pub(super) fn check_table_and_schema_parity(case: Case) {
    let scratch = case_scratch("g4", case);
    let source = build_source(scratch.path(), "source.sqlite");
    let copy = case.temp_copy(&scratch);
    let key = read_key();
    let expected_tables = expected_tables();
    let expected_schema = expected_schema();

    let source_tables = all_table_counts(&source, None).expect("count the source's tables");
    let fixture_tables =
        all_table_counts(&copy, Some(&key[..])).expect("count the fixture's tables");
    assert_eq!(source_tables, expected_tables, "{}: the source's table counts", case.name());
    assert_eq!(fixture_tables, expected_tables, "{}: the fixture's table counts", case.name());

    let source_schema = schema_objects(&source, None).expect("list the source's schema");
    let fixture_schema =
        schema_objects(&copy, Some(&key[..])).expect("list the fixture's schema");
    assert_eq!(source_schema, expected_schema, "{}: the source's schema objects", case.name());
    assert_eq!(fixture_schema, expected_schema, "{}: the fixture's schema objects", case.name());
}

/// G5: the fixture, opened with the key, renders byte for byte to `expected-content.txt`, and so
/// does the plaintext source built from `source.sql`.
pub(super) fn check_content(case: Case) {
    let scratch = case_scratch("g5", case);
    let copy = case.temp_copy(&scratch);
    let key = read_key();
    let expected = expected_content();

    let fixture_conn = open_raw(&copy, Some(&key[..])).expect("open the fixture with the key");
    assert_eq!(
        render_content(&fixture_conn),
        expected,
        "{}: the fixture's content differs from expected-content.txt",
        case.name()
    );
    drop(fixture_conn);

    let source = build_source(scratch.path(), "source.sqlite");
    let source_conn = open_raw(&source, None).expect("open the plaintext source");
    assert_eq!(
        render_content(&source_conn),
        expected,
        "{}: the plaintext source differs from expected-content.txt",
        case.name()
    );
}

/// G6: `verify_encrypted_copy` with a wrong key refuses with exactly the `integrity_check`
/// refusal, and its description text matches too. Both ports pin the same two values.
pub(super) fn check_wrong_key(case: Case) {
    let scratch = case_scratch("g6", case);
    let source = build_source(scratch.path(), "source.sqlite");
    let copy = case.temp_copy(&scratch);
    let err = verify_encrypted_copy(&source, &copy, &WRONG_KEY)
        .expect_err("a wrong key must be refused");
    assert_eq!(
        err,
        MigrationError::Sqlite {
            step: "integrity_check".to_string(),
            detail: "file is not a database".to_string(),
        },
        "{}: the wrong-key refusal",
        case.name()
    );
    assert_eq!(
        err.to_string(),
        "estate encryption integrity_check failed: file is not a database",
        "{}: the wrong-key description text",
        case.name()
    );
}

pub(super) fn check_tamper(cases: &[Case]) {
    let key = read_key();
    let details: Vec<(String, String)> = cases
        .iter()
        .map(|&case| (case.name(), tamper_detail(case, &key)))
        .collect();
    let first = &details[0].1;
    assert!(
        details.iter().all(|(_, detail)| detail == first),
        "the tamper detail differs between cases: {details:?}"
    );
}

fn tamper_detail(case: Case, key: &[u8; 32]) -> String {
    let scratch = case_scratch("g7", case);
    let copy = case.temp_copy(&scratch);
    let mut bytes = std::fs::read(&copy).expect("read the copy");
    assert!(
        bytes.len() > TAMPER_OFFSET,
        "{}: {} bytes, too short to tamper at {TAMPER_OFFSET}",
        case.name(),
        bytes.len()
    );
    bytes[TAMPER_OFFSET] ^= 0x01;
    std::fs::write(&copy, &bytes).expect("write the tampered copy");

    let detail = match assert_integrity(&copy, Some(&key[..])) {
        Err(MigrationError::Sqlite { step, detail }) if step == "integrity_check" => detail,
        other => panic!(
            "{}: expected a Sqlite refusal at integrity_check, observed {other:?}",
            case.name()
        ),
    };
    assert!(
        !detail.is_empty() && detail != "no result rows" && !detail.starts_with('"'),
        "{}: the detail {detail:?} is empty, \"no result rows\" or a quoted findings list",
        case.name()
    );
    detail
}

/// G8: the case's committed fixture exists and is under `MAX_FIXTURE_BYTES`.
pub(super) fn check_fixture_present(case: Case) {
    let path = case.require_fixture();
    assert!(path.is_file(), "{}: {} is not a file", case.name(), path.display());
}
