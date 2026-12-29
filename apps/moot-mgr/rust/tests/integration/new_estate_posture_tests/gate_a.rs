// Gate a: an encrypted default estate makes a ciphertext estate.

use moot_mgr::NewEstatePostureSource;

use super::support::{
    assert_provisions_ciphertext, backup_records, write_default_estate, CatalogState, Case,
};

/// Gate a, the default estate reads encrypted. A fresh estates directory takes a ciphertext
/// SQLite estate that opens with the directory key. The key is created beside it, and its backup
/// record goes to the sibling folder of a bare admin engine.
#[test]
fn gate_a_encrypted_posture_writes_ciphertext_default_estate() {
    let case = Case::new("a-default");
    write_default_estate(CatalogState::Encrypted);
    let mut admin = case.admin(NewEstatePostureSource::DefaultEstate);
    assert_provisions_ciphertext(&case, &mut admin, "PostureA");
    drop(admin);
    assert_eq!(
        backup_records(&case.backup()).len(),
        1,
        "the first key writes one backup record in the sibling folder"
    );
}
