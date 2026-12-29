// integer_row_key.rs
//
// Content-derived `RowKey` for a single-column primary key declared
// `ColumnType::Int` (encoding v1): SHA-256 over the domain prefix
// `PersistenceKit.integerRowKey.v1\0` followed by the value as 8 big-endian
// bytes (two's complement), its first 16 bytes placed as a version-5 UUID.
// Swift `RowKeyDerivation.integerRowKey` is its twin and asserts the same
// vectors as `tests::integer_row_key_shared_vectors`.

use uuid::Uuid;
use crate::{ColumnType, TableDeclaration};

/// Domain prefix: keeps these keys apart from any other SHA-256 derived UUID.
const DOMAIN: &[u8] = b"PersistenceKit.integerRowKey.v1\0";

/// Derive the `RowKey` of a row whose single primary-key column is declared
/// `ColumnType::Int` and holds `value`. Equal values give the same key on
/// every store and in both ports.
pub fn integer_row_key(value: i64) -> Uuid {
    let mut input = DOMAIN.to_vec();
    input.extend_from_slice(&value.to_be_bytes());
    super::uuid_from_digest(&super::sha256::hash(&input))
}

/// True when `table` keys an integer by `integer_row_key`: its primary key is
/// exactly one column and the declaration types that column `ColumnType::Int`.
/// The declared type is the gate, never the storage or server type, so a Bool
/// or Bitmap key stored as an integer does not qualify.
pub(crate) fn keys_by_integer(table: &TableDeclaration) -> bool {
    let [key] = table.primary_key.as_slice() else { return false };
    table.columns.iter().any(|column| &column.name == key && column.column_type == ColumnType::Int)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Literals computed outside the code (Python hashlib) from the contract's
    /// encoding; the Swift port asserts the same table.
    #[test]
    fn integer_row_key_shared_vectors() {
        for (value, expected) in [
            (0, "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
            (1, "24645161-17d4-5be8-bc7b-3721c9a75bc5"),
            (-1, "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
            (42, "052187c2-1ba7-5b50-95dd-f38323c2229a"),
            (i64::MIN, "4a919fb4-3264-59f9-b57d-5c9439bb7213"),
            (i64::MAX, "689af5fc-c45f-595b-965c-ae839ec6010d"),
        ] {
            assert_eq!(integer_row_key(value).to_string(), expected, "{value}");
        }
    }
}
