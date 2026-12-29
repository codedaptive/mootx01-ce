//! `ColumnDeclaration`: one declared column, its builders and typed constructors.

use super::ColumnRole;
use crate::types::{ColumnType, TypedValue};

#[derive(Debug, Clone)]
pub struct ColumnDeclaration {
    pub name: String,
    pub column_type: ColumnType,
    pub nullable: bool,
    pub default_value: Option<TypedValue>,
    /// Semantic role for temporal filtering. None means the column
    /// has no special role in the as-of filter.
    pub role: Option<ColumnRole>,
}

impl ColumnDeclaration {
    pub fn new(name: impl Into<String>, column_type: ColumnType) -> Self {
        ColumnDeclaration {
            name: name.into(),
            column_type,
            nullable: false,
            default_value: None,
            role: None,
        }
    }

    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    pub fn with_default(mut self, value: TypedValue) -> Self {
        self.default_value = Some(value);
        self
    }

    // Convenience constructors.
    pub fn uuid(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Uuid)
    }
    /// Bitmap column with a `DEFAULT 0`, matching `ColumnDeclaration.bitmap(_:nullable:default:)`,
    /// which mints a `.bitmap(0)` default unless overridden. Both ports must emit identical
    /// DDL for equivalent declarations (layout-signature parity), so the default is part of the layout.
    pub fn bitmap(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Bitmap).with_default(TypedValue::Bitmap(0))
    }
    pub fn text(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Text)
    }
    pub fn timestamp(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Timestamp)
    }
    pub fn int(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Int)
    }
    pub fn float(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Float)
    }
    pub fn bool_col(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Bool)
    }
    pub fn blob(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Blob)
    }
    pub fn json(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Json)
    }
    pub fn hlc(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Hlc)
    }
    /// HLC column tagged as the row-creation timestamp for
    /// as-of temporal filtering.
    pub fn created_hlc(name: impl Into<String>) -> Self {
        let mut col = Self::new(name, ColumnType::Hlc);
        col.role = Some(ColumnRole::CreatedHlc);
        col
    }
    /// HLC column tagged as the row-tombstone timestamp for
    /// as-of temporal filtering. Nullable by
    /// convention — a nil tombstone means "still live."
    pub fn tombstoned_hlc(name: impl Into<String>) -> Self {
        let mut col = Self::new(name, ColumnType::Hlc);
        col.nullable = true;
        col.role = Some(ColumnRole::TombstonedHlc);
        col
    }
    pub fn fingerprint(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Fingerprint)
    }
    /// Builder: set the column role for temporal filtering.
    pub fn with_role(mut self, role: ColumnRole) -> Self {
        self.role = Some(role);
        self
    }
}
