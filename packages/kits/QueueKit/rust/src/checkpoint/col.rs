// col: a column of the QueueKit jobs table.

use crate::persistencekit::QUEUE_KIT_TABLE_NAME as TABLE;
use persistence_kit::Column;

pub(super) fn col(name: &str) -> Column {
    Column::new(TABLE, name)
}
