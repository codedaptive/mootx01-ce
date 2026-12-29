// codechi:test zit
//! The update carries the row on SQLite: keyed tables, transactions, text keys, generated columns.

use crate::common::uncached_sqlite_storage;
use std::collections::HashSet;

use super::support::*;
use super::support_checks::*;
use super::support_checks_keys::*;
use super::support_checks_generated::*;

// ── SQLite ───────────────────────────────────────────────────────────────

#[test]
fn sqlite_update_carries_post_update_row_per_row() {
    check_update_carries_post_update_row_per_row(&*uncached_sqlite_storage!(), Path::Pooled);
}

#[test]
fn sqlite_update_matching_no_row_emits_no_change() {
    check_update_matching_no_row_emits_no_change(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_failed_update_emits_no_change() {
    check_failed_update_emits_no_change(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_rolled_back_update_emits_no_change() {
    check_rolled_back_update_emits_no_change(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_committed_transaction_update_carries_row() {
    check_update_carries_post_update_row_per_row(&*uncached_sqlite_storage!(), Path::Transaction);
}

#[test]
fn sqlite_update_rewriting_primary_key_carries_post_update_row_and_key() {
    check_update_rewriting_primary_key(&*uncached_sqlite_storage!(), Path::Pooled);
}

/// The same-value SET column `tag` stays out of changed_columns while values
/// carries the whole row.
#[test]
fn sqlite_update_keeps_changed_columns_while_carrying_row() {
    check_update_changed_columns(
        &*uncached_sqlite_storage!(),
        Some(HashSet::from(["body".to_string()])),
    );
}

/// K-481: a TEXT primary key emits under the B-11 delete rule.
#[test]
fn sqlite_text_primary_key_update_emits_under_delete_key() {
    check_text_primary_key_update(&*uncached_sqlite_storage!());
}

/// K-481 and K-591: a rewritten TEXT key emits under the post-update key, which the
/// later delete of that row announces too.
#[test]
fn sqlite_text_primary_key_rewrite_emits_under_delete_key() {
    check_text_primary_key_rewrite(&*uncached_sqlite_storage!());
}

/// A declared STORED generated column over a SET column and a per-row column: each
/// change carries its own row's post-update generated value.
#[test]
fn sqlite_update_carries_post_update_generated_column() {
    check_update_carries_post_update_generated_column(&*uncached_sqlite_storage!());
}
