//! table_layout_signature_text: the canonical layout signature text of one table.

use crate::schema::{ColumnRole, TableDeclaration};
use crate::types::ColumnType;
use std::fmt::Write as _;

/// Canonical name of a column type in the layout signature (the `ColumnType` raw values).
pub(crate) fn column_type_name(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Uuid => "uuid",
        ColumnType::Bitmap => "bitmap",
        ColumnType::Text => "text",
        ColumnType::Timestamp => "timestamp",
        ColumnType::Float => "float",
        ColumnType::Int => "int",
        ColumnType::Bool => "bool",
        ColumnType::Blob => "blob",
        ColumnType::Json => "json",
        ColumnType::Hlc => "hlc",
        ColumnType::Fingerprint => "fingerprint",
    }
}

/// Canonical name of a column role (the `ColumnRole` raw values).
fn column_role_name(role: ColumnRole) -> &'static str {
    match role {
        ColumnRole::CreatedHlc => "createdHlc",
        ColumnRole::TombstonedHlc => "tombstonedHlc",
    }
}

/// Canonical layout signature text for one table. See
/// [`layout_signature_text`](super::layout_signature_text) for the format contract.
pub fn table_layout_signature_text(table: &TableDeclaration) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "table={}", table.name);
    for column in &table.columns {
        let def = match &column.default_value {
            Some(value) => value.type_description(),
            None => "-",
        };
        let role = match column.role {
            Some(r) => column_role_name(r),
            None => "-",
        };
        let _ = writeln!(
            out,
            "  col={} type={} null={} default={} role={}",
            column.name,
            column_type_name(column.column_type),
            u8::from(column.nullable),
            def,
            role
        );
    }
    for gen in &table.generated_columns {
        let _ = writeln!(
            out,
            "  gen={} type={}",
            gen.name,
            column_type_name(gen.column_type)
        );
    }
    let _ = writeln!(out, "  pk={}", table.primary_key.join(","));
    for constraint in &table.unique_constraints {
        let _ = writeln!(out, "  unique={}", constraint.join(","));
    }
    let _ = writeln!(
        out,
        "  appendOnly={} hashable={}",
        u8::from(table.append_only),
        u8::from(table.hashable)
    );
    out
}
