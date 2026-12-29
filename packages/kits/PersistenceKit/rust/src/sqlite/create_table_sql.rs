//! The `CREATE TABLE` statement for a table declaration.

use super::*;

pub(super) fn create_table_sql(decl: &TableDeclaration) -> String {
    let mut parts: Vec<String> = Vec::new();
    for col in &decl.columns {
        let mut line = format!("{} {}", quote_identifier(&col.name), native_type(col.column_type));
        if !col.nullable {
            line.push_str(" NOT NULL");
        }
        if let Some(ref dv) = col.default_value {
            line.push_str(&format!(" DEFAULT {}", default_literal_sql(dv)));
        }
        parts.push(line);
    }
    // Generated columns are always STORED so the layout is the same on every backend.
    for gen in &decl.generated_columns {
        parts.push(format!(
            "{} {} GENERATED ALWAYS AS ({}) STORED",
            quote_identifier(&gen.name),
            native_type(gen.column_type),
            gen.expression.render_sql()
        ));
    }
    if !decl.primary_key.is_empty() {
        let cols = decl
            .primary_key
            .iter()
            .map(|c| quote_identifier(c))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("PRIMARY KEY ({cols})"));
    }
    for unique in &decl.unique_constraints {
        let cols = unique
            .iter()
            .map(|c| quote_identifier(c))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("UNIQUE ({cols})"));
    }
    format!(
        "CREATE TABLE IF NOT EXISTS {} (\n  {}\n)",
        quote_identifier(&decl.name),
        parts.join(",\n  ")
    )
}
