//! Inherent impl of `FormalContext`: `from_row_attribute_views`, construction
//! from `(field, value)` row views. This split is Rust-only: Swift keeps
//! `FormalContext.from(rowAttributeViews:)` in FormalConceptAnalysis.swift.

use super::{FormalAttribute, FormalContext};

impl FormalContext {
    /// Builds a `FormalContext` from row-attribute-view data.
    /// Each element of `views` is the attribute list for one row,
    /// expressed as `(field, value)` pairs. Each pair maps to
    /// `FormalAttribute { namespace: "row", key: field.to_string(),
    /// value: value.to_string() }`.
    pub fn from_row_attribute_views(views: &[Vec<(u8, u8)>]) -> Self {
        let rows: Vec<Vec<FormalAttribute>> = views
            .iter()
            .map(|attrs| {
                attrs
                    .iter()
                    .map(|(field, value)| {
                        FormalAttribute::new("row", &field.to_string(), &value.to_string())
                    })
                    .collect()
            })
            .collect();
        FormalContext::new(&rows)
    }
}
