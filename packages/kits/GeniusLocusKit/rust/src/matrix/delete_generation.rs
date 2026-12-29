//! Removes one stored matrix generation.
use locus_kit::id_binding::text_id_eq;
use persistence_kit::*;

use crate::matrix::MatrixRecordError;

/// Deletes generation `gen` of estate `id`: its cells, then its generation row.
///
/// Two set-based deletes, so the removal costs two statements whatever the
/// generation's size and runs whole inside the caller's transaction. Cells go
/// first so no cell is ever left without its generation row.
pub(crate) fn delete_generation(rows: &dyn RowStore, id: &str, gen: &str) -> Result<(), MatrixRecordError> {
    for table in ["matrix_cells", "matrix_generations"] {
        rows.delete(table, &predicate(table, id, gen))?;
    }
    Ok(())
}

fn predicate(table: &str, id: &str, gen: &str) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_id_eq(Column::new(table, "estate_id"), &id.to_lowercase()),
        StoragePredicate::Eq(Column::new(table, "generation"), TypedValue::Text(gen.into())),
    ])
}
