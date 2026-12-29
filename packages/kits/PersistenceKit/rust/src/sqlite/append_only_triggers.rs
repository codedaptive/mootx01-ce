//! The triggers that make an append-only table refuse updates and deletes.

use super::*;

pub(super) fn append_only_triggers(decl: &TableDeclaration) -> Vec<String> {
    if !decl.append_only {
        return Vec::new();
    }
    let t = &decl.name;
    // The table name, each derived trigger name and the abort message are
    // built whole and then quoted: identifiers through `quote_identifier`,
    // the message through `quote_string_literal`. Validated names contain
    // neither quote character, so for them the bytes are the trigger SQL
    // every existing estate already carries.
    let table = quote_identifier(t);
    let message = quote_string_literal(&format!("table {t} is append-only"));
    let no_update = quote_identifier(&format!("trg_{t}_no_update"));
    let no_delete = quote_identifier(&format!("trg_{t}_no_delete"));
    vec![
        format!(
            "CREATE TRIGGER IF NOT EXISTS {no_update} BEFORE UPDATE ON {table} \
             BEGIN SELECT RAISE(ABORT, {message}); END"
        ),
        format!(
            "CREATE TRIGGER IF NOT EXISTS {no_delete} BEFORE DELETE ON {table} \
             BEGIN SELECT RAISE(ABORT, {message}); END"
        ),
    ]
}
