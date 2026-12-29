//! Core typed value carrier.
//!
//! Every value crossing the kit boundary is wrapped in TypedValue;
//! backends pattern-match on the variant and emit backend-native
//! wire format. The variant set is closed.

/// Stable row identifier (a UUID).
pub type RowKey = uuid::Uuid;

mod column;
mod column_type;
mod column_type_is_stored_as_text;
mod row_handle;
mod storage_row;
mod typed_value;
mod typed_value_is_stored_as_text;

pub use column::Column;
pub use column_type::ColumnType;
pub use row_handle::RowHandle;
pub use storage_row::StorageRow;
pub use typed_value::TypedValue;
