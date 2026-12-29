//! The identifier vectors of R-85 (contract section 4, V-ACCEPT and V-REFUSE)
//! against `persistence_kit::error::validate_sql_identifier`, and the
//! declaration check (R7) against `SchemaDeclaration::validate_table_names`.
//!
//! The vectors are the parity fixture the Swift port also runs. Both ports
//! take the same scalars: the `\u{301}` combining accent, the NUL scalar
//! `\u{0}`, the full-width `\u{FF41}` and the accented `\u{e9}` are the
//! non-ASCII and control scalars the one rule refuses.
//! The rule is: non-empty; the first scalar in `[A-Za-z_]`; every further
//! scalar in `[A-Za-z0-9_]`; ASCII only.
//!
//! The V cases check the exact refused payload: a refusal must name the input
//! unchanged, byte for byte, so the error can be shown to the operator.
//!
//! The V cases call `validate_sql_identifier` directly. The R7 cases call
//! `SchemaDeclaration::validate_table_names`, the declaration check that runs
//! before any backend SQL is built.

/// Declares one test that asserts `validate_sql_identifier` accepts `$name`.
/// `$doc` becomes the test's doc comment: what the vector proves.
macro_rules! accept_vector {
    ($test:ident, $name:literal, $doc:literal) => {
        #[doc = $doc]
        #[test]
        fn $test() {
            let name: &str = $name;
            assert!(
                validate_sql_identifier(name).is_ok(),
                "{name:?} is a valid identifier and must be accepted"
            );
        }
    };
}

/// Declares one test that asserts `validate_sql_identifier` refuses `$name`
/// with `InvalidIdentifier` carrying exactly that input. `$doc` becomes the
/// test's doc comment.
macro_rules! refuse_vector {
    ($test:ident, $name:literal, $doc:literal) => {
        #[doc = $doc]
        #[test]
        fn $test() {
            let name: &str = $name;
            match validate_sql_identifier(name) {
                Err(StorageError::InvalidIdentifier { name: refused }) => {
                    assert_eq!(refused, name, "the refused payload must be the input, unchanged");
                }
                other => panic!("{name:?} must be refused as InvalidIdentifier, got {other:?}"),
            }
        }
    };
}

mod support;

mod r7_declaration;
mod r7_operations;
mod vectors;
