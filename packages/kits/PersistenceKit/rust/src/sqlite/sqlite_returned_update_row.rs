//! One row an `UPDATE ... RETURNING` gave back.

use super::*;

pub(super) struct SqliteReturnedUpdateRow {
    pub(super) key: Option<RowKey>,
    pub(super) projection: Option<BTreeMap<String, TypedValue>>,
    pub(super) values: Option<BTreeMap<String, TypedValue>>,
}
