// context_synthesizer/meta_or_default.rs
//
// The `meta_or_default` function.

use super::DrawerRowMeta;

pub(super) fn meta_or_default(meta: &[DrawerRowMeta], idx: usize) -> DrawerRowMeta {
    meta.get(idx).cloned().unwrap_or_default()
}
