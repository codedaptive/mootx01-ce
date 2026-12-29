// Provisioning through the shipped admin entry point, and the checks the gates share on its
// result.

use std::path::Path;

use moot_mgr::admin_payloads::EstateAdminRequest;
use moot_mgr::estate_admin::{AdminError, EstateAdmin};

use super::case::Case;
use super::files::{assert_ciphertext, assert_directory_key, estate_file, estate_file_ids};
use super::open::open_with_directory_key;
use super::NOW;

/// The request for one LocusOnly estate on `backend`, the kind the Swift twin uses too.
/// `EstateAdmin::provision` settles the posture and the key in `make_storage`, before the
/// coordinator wires any kind-specific sub-store, so the kind does not change what these
/// gates check. LocusOnly wires no Corpus or VectorStore.
pub(crate) fn request(name: &str, backend: &str) -> EstateAdminRequest {
    EstateAdminRequest {
        estate_name: name.to_string(),
        kind: "LocusOnly".to_string(),
        backend: backend.to_string(),
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: "None".to_string(),
        owner: "posture-tests".to_string(),
    }
}

/// Provision one SQLite estate through the shipped admin entry point and return the file id of
/// the one `.sqlite` file it adds to the estates directory. The file is named by the storage's own
/// id, which is not the estate uuid `provision` returns (the store mints that one when it opens
/// the file), so the new file is found by listing the directory before and after.
pub(crate) fn provision_sqlite(admin: &mut EstateAdmin, estates: &Path, name: &str) -> String {
    let before = estate_file_ids(estates);
    let result = admin
        .provision(&request(name, "SQLite"), NOW)
        .expect("provision a SQLite estate");
    assert!(result.estate_uuid.is_some(), "provision returns a uuid");
    let added: Vec<String> =
        estate_file_ids(estates).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 1, "one provision adds one .sqlite file, got {added:?}");
    added.into_iter().next().expect("one added file")
}

/// Provision one SQLite estate through `admin`, then check that it is ciphertext under the
/// directory key and that the key file exists.
pub(crate) fn assert_provisions_ciphertext(case: &Case, admin: &mut EstateAdmin, name: &str) {
    let estates = case.estates();
    let uuid = provision_sqlite(admin, &estates, name);
    assert_ciphertext(&estate_file(&estates, &uuid));
    assert_directory_key(&estates);
    drop(open_with_directory_key(&estates, &uuid));
}

/// The K refusal: the typed error, and the text the contract sets around its detail.
pub(crate) fn assert_key_unavailable(err: &AdminError) {
    assert!(
        matches!(err, AdminError::EstateKeyUnavailable { .. }),
        "expected EstateKeyUnavailable, got {err:?}"
    );
    let text = err.detail();
    assert!(text.starts_with("estate key unavailable: "), "{text}");
    assert!(text.ends_with("; no estate was created"), "{text}");
}
