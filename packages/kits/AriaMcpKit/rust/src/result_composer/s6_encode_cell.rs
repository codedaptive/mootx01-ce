//! `s6_encode_cell`: the presentation text of one S6 cell.

use super::{format_float, s6_quote_if_needed, TabularCellValue};

/// Encode one S6 cell value for presentation.
/// Text cells are quoted by `s6_quote_if_needed` when they require it.
pub fn s6_encode_cell(value: &TabularCellValue) -> String {
    match value {
        TabularCellValue::Text(s) => s6_quote_if_needed(s),
        TabularCellValue::Integer(i) => i.to_string(),
        TabularCellValue::Float(d) => format_float(*d),
        TabularCellValue::Bool(b) => if *b { "true" } else { "false" }.to_string(),
    }
}
