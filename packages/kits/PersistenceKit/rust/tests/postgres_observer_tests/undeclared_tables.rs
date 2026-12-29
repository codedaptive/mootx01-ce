// codechi:test zit
//! Updates and deletes on tables without a declared key column, or keyed by row id.

use crate::common;
use crate::common::TestDatabase;
use super::support_no_key::*;
use super::support_no_key_case::*;
use super::support_row_id::*;
use super::support_row_id_case::*;

/// G11 (K-479). Update and delete on a table with no key column succeed on the
/// pooled store and inside a transaction block. They return the server's
/// affected-row count and record no change, so the observer sees only the
/// inserts. A table has no key column when it is declared with an empty primary
/// key and no `row_id` column, or when it is not declared at all.
// slow: live PostgreSQL test: it creates four databases of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_update_and_delete_without_a_key_column_succeed() {
    let test = "postgres_update_and_delete_without_a_key_column_succeed";
    let Some(base) = common::pg_base_url(test) else {
        return;
    };
    let mut failures = Vec::new();
    for (table, declared) in [(NO_KEY_DECLARED, true), (NO_KEY_UNDECLARED, false)] {
        for in_transaction in [false, true] {
            // Fresh estates isolate failures, so all four paths report even when
            // a statement aborts a transaction or a case assertion panics.
            let db = TestDatabase::create(&base);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_no_key_case(&db, table, declared, in_transaction);
            }));
            if let Err(error) = result {
                let detail = error
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| error.downcast_ref::<&str>().copied())
                    .unwrap_or("non-string panic");
                failures.push(format!("{table}, in_transaction={in_transaction}: {detail}"));
            }
        }
    }
    assert!(failures.is_empty(), "G11 cases failed:\n{}", failures.join("\n"));
}

/// K-536 twin of G11. An undeclared dataset table whose TEXT `row_id` column holds
/// UUID text, with no primary-key column, keys its update and delete changes by
/// `row_id`. Each run is pooled, then inside one transaction block, where the
/// changes arrive at the commit. Failures from both runs are collected, so each
/// one shows.
// slow: live PostgreSQL test: it creates two databases of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_undeclared_table_with_row_id_keys_update_and_delete() {
    let test = "postgres_undeclared_table_with_row_id_keys_update_and_delete";
    let Some(base) = common::pg_base_url(test) else {
        return;
    };
    let mut failures = Vec::new();
    for in_transaction in [false, true] {
        let db = TestDatabase::create(&base);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_row_id_case(&db, in_transaction);
        }));
        if let Err(error) = result {
            failures.push(format!(
                "in_transaction={in_transaction}: {}",
                panic_text(&*error)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "K-536 cases failed:\n{}",
        failures.join("\n")
    );
}
