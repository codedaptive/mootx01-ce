// context_synthesizer/currently_believed_rate.rs
//
// The `currently_believed_rate` function.

use crate::hybrid_recall::DrawerRow;

use super::DrawerRowMeta;
use super::meta_or_default::meta_or_default;

/// Fraction of rows whose meta marks them "currently believed".
/// Treats missing meta as default (true).
pub fn currently_believed_rate(rows: &[DrawerRow], meta: &[DrawerRowMeta]) -> f32 {
    if rows.is_empty() {
        return 0.0;
    }
    let count = (0..rows.len())
        .filter(|&i| meta_or_default(meta, i).is_currently_believed)
        .count();
    count as f32 / rows.len() as f32
}
