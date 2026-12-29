//! The InMemory refusal of an undeclared table, checked by two vectors.

use persistence_kit::{SchemaDeclaration, StorageError};

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;

/// V1 on InMemory, and V6 on InMemory. InMemory keeps no undeclared tables, so a
/// write to a name no declaration names fails with `InvalidQuery` and announces no
/// change. `row_id` is written when `form` is given and omitted otherwise.
pub(super) fn check_inmemory_undeclared_refused(target: &Target, form: Option<Form>, failures: &mut Vec<String>) {
    let label = format!("{} undeclared row_id {form:?}", target.label);
    let (storage, _) = target.storage();
    if ok(
        failures,
        &format!("{label}: open with no declared tables"),
        storage.open(&SchemaDeclaration::new(KIT, 1, vec![])),
    )
    .is_none()
    {
        return;
    }
    let Some(rx) = ok(
        failures,
        &format!("{label}: observe"),
        storage.observer().observe(UNDECLARED_ON_INMEMORY, all_events()),
    ) else {
        return;
    };

    let result = in_path(&*storage, target.path, |rows| {
        rows.insert(UNDECLARED_ON_INMEMORY, row(form.map(Form::value), "a", "x"))
    });
    match result {
        Err(StorageError::InvalidQuery { .. }) => {}
        Err(error) => failures.push(format!(
            "{label}: insert into an undeclared table: expected InvalidQuery, got {error}"
        )),
        Ok(handle) => failures.push(format!(
            "{label}: insert into an undeclared table: expected InvalidQuery, got a row keyed {}",
            handle.key
        )),
    }
    let got = changes_after(&rx, 0);
    expect_changes(failures, &format!("{label}: changes"), &got, &[]);
    close(&*storage, &label, failures);
}
