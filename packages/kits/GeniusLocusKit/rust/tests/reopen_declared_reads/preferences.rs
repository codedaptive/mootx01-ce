// codechi:test zit
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;
use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::estate_preference_table::EstatePreferenceTable;

use crate::scratch::ScratchDir;

use super::support::{assert_nothing_refused, db, open, provision_and_close, reopened, NOW};

// ---------------------------------------------------------------------------
// Preferences, kinds and the frozen open
// ---------------------------------------------------------------------------

#[test]
fn a_reopened_estates_preferences_read_their_stored_values() {
    let scratch = ScratchDir::new("reopen-prefs");
    let path = db(&scratch);
    provision_and_close(EstateKind::Glk, &path, |coord, handle| {
        coord.provision_preference(handle, EstatePreferenceKey::Consolidation, EstatePreferenceValue::Off, NOW)
            .expect("write the preference");
    });

    let (wrapper, storage) = reopened(&path);
    assert_eq!(EstatePreferenceTable::new(Arc::clone(&storage)).setting("consolidation").expect("read"),
        Some("off".to_string()));
    assert_nothing_refused(&wrapper);

    let (wrapper, storage) = reopened(&path);
    let (coord, handle) = open(&storage, false);
    assert_eq!(coord.provisioned_preference(&handle, EstatePreferenceKey::Consolidation).expect("read"),
        EstatePreferenceValue::Off, "the stored off, not the default on");
    assert_nothing_refused(&wrapper);
}
