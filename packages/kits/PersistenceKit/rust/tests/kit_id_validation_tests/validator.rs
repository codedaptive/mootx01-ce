// codechi:test zit
//! Core: the validator through the public `validate_table_names` seam.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Core: the validator through the public `validate_table_names` seam
// ─────────────────────────────────────────────────────────────────

/// Every refused ID, including the two padded IDs, fails the declaration check
/// with ConstraintViolation.
#[test]
fn kit_id_invalid_vectors_rejected() {
    for bad in REFUSED_KIT_IDS {
        assert_refused(
            SchemaDeclaration::new(bad, 1, vec![]).validate_table_names(),
            format!("the declaration check on {bad:?}"),
        );
    }
}

/// Every accepted ID passes the declaration check, including both inclusive
/// boundaries and the punctuation run.
#[test]
fn kit_id_printable_ascii_vectors_accepted() {
    for kit in accepted_kit_ids() {
        assert_eq!(
            SchemaDeclaration::new(kit.as_str(), 1, vec![]).validate_table_names(),
            Ok(()),
            "{kit:?} is printable ASCII and must be accepted"
        );
    }
}

/// An invalid table name with an invalid kit ID reports the table, not the kit ID.
#[test]
fn kit_id_sql_identifier_failure_precedes_invalid_id() {
    let declared = SchemaDeclaration::new("a b", 1, vec![uuid_table("bad-name")]);
    assert_eq!(
        declared.validate_table_names(),
        Err(StorageError::InvalidIdentifier { name: "bad-name".to_string() })
    );
}
