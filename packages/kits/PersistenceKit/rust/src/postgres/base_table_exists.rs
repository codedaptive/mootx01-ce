//! The catalog probe behind `table_exists`, `audit_table_exists` and the
//! schema ledger read.

use crate::error::StorageResult;
use postgres::Client;

/// Whether a base table named `name` resolves on the connection's pinned
/// search path. The lookup is `pg_class` at `to_regclass(quote_ident($1))`,
/// the name bound as a parameter and quoted, so it is case-sensitive as a read
/// is. Present iff the row's `relkind` is `r` (table) or `p` (partitioned
/// table); a view, an index or a sequence of that name is `false`. A failed
/// statement is the error `map_pg_err` gives it, never `false`.
pub(super) fn base_table_exists(client: &mut Client, name: &str) -> StorageResult<bool> {
    let rows = client
        .query(
            "SELECT c.relkind::text FROM pg_class c WHERE c.oid = to_regclass(quote_ident($1))",
            &[&name],
        )
        .map_err(|e| super::map_pg_err(e, name))?;
    Ok(rows.first().is_some_and(|row| {
        let relkind: String = row.get(0);
        relkind == "r" || relkind == "p"
    }))
}
