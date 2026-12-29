//! `TabularCellValue`, a typed S6 cell value.

/// A typed S6 tabular cell value.
#[derive(Debug, Clone, PartialEq)]
pub enum TabularCellValue {
    Text(String),
    Integer(i64),
    Float(f64),
    Bool(bool),
}
