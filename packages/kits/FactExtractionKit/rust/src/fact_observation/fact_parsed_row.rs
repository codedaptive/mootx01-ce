use std::collections::BTreeMap;

/// One accepted row of a Tiny output as the parser accepted it: its template
/// fields (fixed fields set) and its evidence quote. Swift: `FactParsedRow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactParsedRow {
    pub fields: BTreeMap<String, String>,
    pub evidence: String,
}
