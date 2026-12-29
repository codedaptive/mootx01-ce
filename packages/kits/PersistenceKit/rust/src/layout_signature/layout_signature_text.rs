//! layout_signature_text: the canonical layout signature text of a whole declaration.

use super::table_layout_signature_text;
use crate::schema::{IndexDeclaration, SchemaDeclaration, TableDeclaration};
use std::fmt::Write as _;

/// Canonical layout signature text for a whole declaration.
///
/// Line-oriented, one trailing `\n` per line. Cross-port stable: equivalent declarations
/// produce byte-identical output in both ports (the cross-port fixture pins it).
pub fn layout_signature_text(schema: &SchemaDeclaration) -> String {
    let mut out = String::new();
    let mut tables: Vec<&TableDeclaration> = schema.tables.iter().collect();
    tables.sort_by(|a, b| a.name.cmp(&b.name));
    for table in tables {
        out.push_str(&table_layout_signature_text(table));
    }
    let mut indices: Vec<&IndexDeclaration> = schema.indices.iter().collect();
    indices.sort_by(|a, b| a.name.cmp(&b.name));
    for index in indices {
        // A collation and a partial index's predicate are part of the index's
        // structure; each token appears only when its field is set.
        let collation = index
            .collation
            .map(|c| format!(" collation={}", c.signature_name()))
            .unwrap_or_default();
        let partial = match &index.predicate {
            Some(_) => format!(" where={}", index.predicate_sql().ok().flatten().unwrap_or_else(|| "<invalid>".into())),
            None => String::new(),
        };
        let _ = writeln!(
            out,
            "index={} table={} cols={} unique={}{}{}",
            index.name,
            index.table,
            index.columns.join(","),
            u8::from(index.unique),
            collation,
            partial
        );
    }
    out
}
