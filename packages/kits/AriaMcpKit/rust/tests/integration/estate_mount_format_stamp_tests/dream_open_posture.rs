use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::EstateOpening;
use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;
use super::backup_for::backup_for;
use super::support::*;

/// A dream opens a pending plaintext estate without changing its key or manifest.
#[test]
fn dream_pending_opens_plaintext() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("dream-encrypted-pending");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    plaintext_estate_at(&record, EstateFormatVersion::CURRENT);
    persistence_kit::ensure_install_key(&record.directory, &backup_for(&record))
        .expect("the install key is written beside the estate");
    assert_eq!(genius_locus_kit::EstateOpenPosture::encryption_pending(&record), Ok(true));
    let path = path_text(&record);
    let key_before = key_bytes(&record);
    let manifest_before = record.manifest_path().exists().then(|| manifest_bytes(&record));
    let mut after_open_ran = false;
    let result = run_one_dreaming_cycle_with_after_open(
        &path, OWNER, EstateOpening::TRANSIENT,
        EstateEncryptionConfig::full_database_with_key(key_bytes(&record)),
        1_700_000_000.0, "dream-pending-session", || { after_open_ran = true; Ok(()) },
    );
    assert!(result.is_ok(), "pending dream must succeed: {result:?}");
    assert!(after_open_ran);
    assert_plaintext_file(&path);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(record.manifest_path().exists().then(|| manifest_bytes(&record)), manifest_before);
}
