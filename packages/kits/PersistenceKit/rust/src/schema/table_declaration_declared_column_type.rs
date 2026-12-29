use super::TableDeclaration;
use crate::types::ColumnType;

impl TableDeclaration {
    pub(crate) fn declared_column_type(&self, column: &str) -> Option<ColumnType> {
        self.columns
            .iter()
            .find(|c| c.name == column)
            .map(|c| c.column_type)
            .or_else(|| {
                self.generated_columns
                    .iter()
                    .find(|g| g.name == column)
                    .map(|g| g.column_type)
            })
    }
}
