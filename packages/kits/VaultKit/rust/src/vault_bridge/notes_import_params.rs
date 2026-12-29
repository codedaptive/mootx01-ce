//! `NotesImportParams`: the inputs `import_notes` takes besides the notes and the estate.

use super::drawer_state::DrawerState;
use super::import_tail::ImportTail;
use genius_locus_kit::EncodeSpeed;

pub(super) struct NotesImportParams<'a> {
    pub(super) source: &'a str,
    pub(super) now: i64,
    pub(super) progress: Option<&'a crate::vault_adapter::VaultProgress<'a>>,
    pub(super) mode: EncodeSpeed,
    pub(super) precomputed_drawer_state: Option<DrawerState>,
    pub(super) tail: ImportTail,
    pub(super) window_hook: Option<&'a mut dyn FnMut()>,
    pub(super) between_hook: Option<&'a mut dyn FnMut()>,
}
