//! The protected text columns of one table.

use super::*;

/// The protected text columns for `table`, or an empty slice when the
/// table has none.
///
/// The name comparison is exact — no prefix rule, no wildcard, no fallback
/// that protects anything — so a new content-bearing table joins the
/// protected set only by being added to
/// [`ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE`] deliberately. The empty slice
/// for every other table is load-bearing: it is what keeps
/// `kg_facts.subject` and every dataset column byte-identical to an unsealed write.
pub(crate) fn protected_cols_for_table(table: &str) -> &'static [&'static str] {
    for (name, columns) in ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE {
        if *name == table {
            return columns;
        }
    }
    &[]
}
