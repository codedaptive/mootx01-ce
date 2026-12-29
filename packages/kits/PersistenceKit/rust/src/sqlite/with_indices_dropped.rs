//! SQLite's index-drop window (`Storage::with_indices_dropped`).
//!
//! Each step takes the write turn and then the connection lock, as `open`
//! does, and neither is held while the caller's block runs. A name's window
//! count and its DDL change under one turn and lock, so two windows on the
//! same name cannot both drop or both recreate it.
//!
//! The windows opened are closed however the call ends: a failed drop, `block`
//! returning `Ok` or `Err`, or a panic unwinding out of `block` or out of a
//! drop step.

mod run_step;
mod unwind;

use std::sync::{MutexGuard, PoisonError};

use run_step::{failure_text, run_step};
use unwind::Unwind;
use super::{create_index_sql, Inner, SqliteStorage};
use crate::sql_quoting::quote_identifier;
use crate::{IndexDeclaration, StorageError, StorageResult};

const OP: &str = "with_indices_dropped";

/// Check `names`, drop each one no other open window holds, run `block`, then
/// recreate each name whose last window this was. The contract:
/// `Storage::with_indices_dropped`.
pub(super) fn with_indices_dropped(
    storage: &SqliteStorage,
    names: &[&str],
    block: &mut dyn FnMut() -> StorageResult<()>,
) -> StorageResult<()> {
    let declarations = droppable_declarations(storage, names)?;
    let mut unwind = Unwind::arm(storage);
    for declaration in &declarations {
        if let Err(reason) = open_window(storage, declaration) {
            // The drop failure leads the error; the names already dropped are
            // recreated, and a recreate failure among them is appended.
            let recreate = close_windows(storage, &unwind.disarm())
                .map(|failure| format!("; {failure}"))
                .unwrap_or_default();
            return Err(StorageError::BackendError {
                underlying: format!("{OP}: drop index \"{}\" failed: {reason}{recreate}", declaration.name),
            });
        }
        unwind.opened.push(declaration);
    }
    let result = block();
    match (close_windows(storage, &unwind.disarm()), result) {
        (None, result) => result,
        (Some(recreate), Ok(())) => Err(StorageError::BackendError { underlying: format!("{OP}: {recreate}") }),
        (Some(recreate), Err(error)) => Err(StorageError::BackendError {
            underlying: format!("{OP}: {recreate}; the block failed first: {error}"),
        }),
    }
}

fn lock_inner(storage: &SqliteStorage) -> Result<MutexGuard<'_, Inner>, StorageError> {
    storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: format!("{OP}: the connection lock is poisoned"),
    })
}

/// The registered declaration of each distinct name, in first-seen order,
/// after the admission check. The first undeclared or UNIQUE name, in the
/// order given, fails with `InvalidQuery` before anything is dropped.
fn droppable_declarations(storage: &SqliteStorage, names: &[&str]) -> StorageResult<Vec<IndexDeclaration>> {
    let _turn = storage.tx_coord.write_turn();
    let mut inner = lock_inner(storage)?;
    inner.require_activated(OP)?;
    let declared = inner.schema.as_ref().map(|schema| schema.indices.as_slice()).unwrap_or_default();
    let mut declarations: Vec<IndexDeclaration> = Vec::new();
    for name in names {
        let declaration = declared.iter().find(|index| index.name == *name).ok_or_else(|| {
            StorageError::InvalidQuery { detail: format!("{OP}: index \"{name}\" is not declared on this storage") }
        })?;
        if declaration.unique {
            return Err(StorageError::InvalidQuery {
                detail: format!("{OP}: index \"{name}\" is UNIQUE; dropping it would let duplicates in"),
            });
        }
        if !declarations.iter().any(|seen| seen.name == declaration.name) {
            declarations.push(declaration.clone());
        }
    }
    Ok(declarations)
}

/// Open one name's window: drop the index when no other window holds it, then
/// count this one. Both paths are gated steps (`run_step`), so a count-only
/// open is refused where a drop would be. A refused or failed step leaves the
/// count unchanged and returns the failure's text.
fn open_window(storage: &SqliteStorage, declaration: &IndexDeclaration) -> Result<(), String> {
    let _turn = storage.tx_coord.write_turn();
    let mut inner = lock_inner(storage).map_err(failure_text)?;
    let name = &declaration.name;
    let drop = (!inner.indices_dropped.contains_key(name))
        .then(|| || Ok(format!("DROP INDEX IF EXISTS {}", quote_identifier(name))));
    run_step(&mut inner, drop)?;
    *inner.indices_dropped.entry(name.clone()).or_insert(0) += 1;
    Ok(())
}

/// Close every window in `opened`, attempting each even after one fails, and
/// return `recreate index "<name>" failed: <text>` for the first that failed.
fn close_windows(storage: &SqliteStorage, opened: &[&IndexDeclaration]) -> Option<String> {
    let mut first_failure = None;
    for declaration in opened {
        if let Err(reason) = close_window(storage, declaration) {
            first_failure.get_or_insert_with(|| format!("recreate index \"{}\" failed: {reason}", declaration.name));
        }
    }
    first_failure
}

/// Close one name's window: count it down, and when no window holds the name
/// any more, recreate the index from its declaration; both are gated steps.
/// The count goes down first, even when the step is refused or the recreate
/// fails, so the last close always attempts the recreate. A refused step
/// recreates nothing; the next writer open recreates an index that a refused
/// or failed step left missing.
///
/// It takes a poisoned lock as it is, so the unwind guard can close the
/// windows of a `block` that panicked while holding it (a panic of its own in
/// `Drop` during the unwind would abort the process).
fn close_window(storage: &SqliteStorage, declaration: &IndexDeclaration) -> Result<(), String> {
    let _turn = storage.tx_coord.write_turn();
    let mut inner = storage.inner.lock().unwrap_or_else(PoisonError::into_inner);
    let name = &declaration.name;
    let remaining = inner.indices_dropped.get(name).map_or(0, |count| count.saturating_sub(1));
    match remaining {
        0 => inner.indices_dropped.remove(name),
        _ => inner.indices_dropped.insert(name.clone(), remaining),
    };
    run_step(&mut inner, (remaining == 0).then(|| || create_index_sql(declaration)))
}
