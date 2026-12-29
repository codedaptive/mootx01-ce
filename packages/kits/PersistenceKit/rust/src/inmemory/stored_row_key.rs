//! StoredRowKey: the key an in-memory row is held under.

use crate::types::RowKey;

/// The key a row is held under: its storage `RowKey` and, for a single-column
/// primary key, the primary-key text the SQLite backend stores for it (a
/// `Text` value as written, a `Uuid` value as its uppercase text).
///
/// Keyless and composite-key rows use a fresh storage slot per insert, as does
/// a single-column key holding neither a UUID nor text. Their announced key is
/// resolved separately (a composite key announces `composite_row_key` of its
/// key columns, an integer in a single key declared Int `integer_row_key`), so
/// a shared `row_id` or key value cannot merge rows. Keyless rows without a
/// decodable `row_id` announce a mint only on insert; updates and deletes
/// record no change.
///
/// The `RowKey` alone is not a row's identity. For a TEXT primary key it is
/// `deterministic_row_key`, which parses a UUID-shaped id without regard to
/// letter case, so `"2A69..."` and `"2a69..."` share one. SQLite keeps those
/// two ids as two rows (TEXT primary key, BINARY collation), and so do shipped
/// estates, where the two ports wrote different letter cases. Keying by the text
/// as well keeps them two rows here too; keyed by `RowKey` alone, a write under
/// the other spelling would replace the row (upsert) or refuse as a duplicate
/// (insert). Ordering is by `RowKey` first, so a table without such twins
/// iterates in `RowKey` order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct StoredRowKey {
    pub(super) row_key: RowKey,
    pub(super) primary_text: Option<String>,
}
