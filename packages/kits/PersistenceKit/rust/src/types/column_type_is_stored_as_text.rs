use super::ColumnType;

impl ColumnType {
    pub(crate) fn is_stored_as_text(&self) -> bool {
        matches!(self, ColumnType::Text | ColumnType::Uuid | ColumnType::Timestamp)
    }
}
