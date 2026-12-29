use super::*;

/// Refuses an inbound drawers or kg_facts row that sends a governed column
/// ([`GOVERNED_COLUMNS`]), or a tunnels row that sends `adjectiveBitmap`, under
/// another letter case (`ConstraintViolation` naming the column, never the
/// value or the key the peer sent).
pub fn refuse_case_variant_columns(table: &str, values: &BTreeMap<String, TypedValue>) -> StorageResult<()> {
    let governed: &[&str] = match table {
        "drawers" | "kg_facts" => &GOVERNED_COLUMNS,
        "tunnels" => &TUNNEL_GOVERNED_COLUMNS,
        _ => return Ok(()),
    };
    for key in values.keys() {
        for column in governed {
            if key != column && key.eq_ignore_ascii_case(column) {
                return Err(StorageError::ConstraintViolation { detail: format!("{column}: sent under another letter case") });
            }
        }
    }
    Ok(())
}
