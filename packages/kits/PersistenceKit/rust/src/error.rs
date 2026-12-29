mod storage_error;
mod storage_error_class;
mod storage_error_display;
mod validate_group_column;
mod validate_projected_columns;
mod validate_sql_identifier;
mod validate_text_predicate_columns;
mod walk_text_predicate_columns;

pub use storage_error::StorageError;
pub use storage_error_class::StorageErrorClass;
pub(crate) use validate_group_column::validate_group_column;
pub use validate_projected_columns::validate_projected_columns;
pub use validate_sql_identifier::validate_sql_identifier;
pub(crate) use validate_text_predicate_columns::validate_text_predicate_columns;
pub(crate) use walk_text_predicate_columns::walk_text_predicate_columns;

pub type StorageResult<T> = Result<T, StorageError>;

#[cfg(test)]
mod storage_error_display_tests;
