//! Ordered, strict integer-only JSON for the complete-content transforms.
//! Objects use pairs, avoiding serde_json's default sorted-map representation.
//! JSON values at nesting depth 128 conservatively preserve the source instead
//! of recursing farther on the native thread stack. This is a narrower domain
//! than the Python interpreter's implementation-dependent recursion limit.

mod table_legend;
mod ending;
mod j;
mod j_impl;
mod parse;
mod encode;
mod unpack;
mod fields;
mod tables;
mod blocks;
mod declarations;

#[cfg(test)]
mod tests;

pub(super) use table_legend::TABLE_LEGEND;
pub(super) use tables::tables;
pub(super) use blocks::blocks;
pub(super) use declarations::declarations;
