// codechi:test zit
// Tests of the R-93 and T13 pre-encryption orphan refusals.

use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::test_support::*;

/// R-93, EstateEncryption Caller duty 12: a registered estate whose canonical
/// file is absent while `estate.sqlite.pre-encryption` sits beside it is refused
/// before any key call. The aside is then the only copy of the estate, and a
/// new estate minted at the canonical path would bury it. Every open form
/// refuses with the guard's text, and the refusal writes nothing.
#[test]
fn r93_an_orphaned_aside_refuses_every_open_form_and_writes_nothing() {
    let dir = scratch("r93-orphan");
    let db = dir.join("estate.sqlite");
    let aside = dir.join("estate.sqlite.pre-encryption");
    std::fs::write(&aside, ORPHAN_ASIDE_BYTES).unwrap();
    let backup = scratch_backup(&dir);
    let expected = orphan_refusal_text(&aside);

    // Registered and not declared plaintext: the open that would otherwise
    // mint a first key for the absent name.
    let registered = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup));
    assert_eq!(registered.expect_err("a registered open beside an orphaned aside is refused").to_string(), expected,
               "the registered open refuses with the R-93 text");
    assert_orphan_refusal_wrote_nothing(&dir, &db, &aside);

    // The old form refuses the same way.
    let old_form = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup));
    assert_eq!(old_form.expect_err("the old form refuses too").to_string(), expected,
               "resolve_file refuses with the same R-93 text");
    assert_orphan_refusal_wrote_nothing(&dir, &db, &aside);

    // A transient open is refused as well. It would create a plaintext estate
    // at the same canonical name and bury the aside just as a keyed one would.
    let transient = EstateOpenPosture::resolve_file_with_key_origin(&db, false, None, Some(&backup));
    assert_eq!(transient.expect_err("a transient open beside an orphaned aside is refused").to_string(), expected,
               "the transient open refuses with the same R-93 text");
    assert_orphan_refusal_wrote_nothing(&dir, &db, &aside);

    // The record entry point gives the same refusal for the same record. It is
    // given the scratch backup through the record-form seam, so even a guard
    // that ran after a key call could not reach the platform-default folder.
    let record = EstateRecord::new("orphan-estate", &dir);
    let record_expected = orphan_refusal_text(&record.directory.join("estate.sqlite.pre-encryption"));
    let via_record = with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record));
    assert_eq!(via_record.expect_err("the record open beside an orphaned aside is refused").to_string(), record_expected,
               "resolve_with_key_origin refuses with the same R-93 text");
    assert_orphan_refusal_wrote_nothing(&dir, &db, &aside);
}

/// The R-93 refusal is the `PreEncryptionOrphan` variant, not only its text:
/// it carries the database and the aside's path text, so a caller can match on
/// the case and the mapping from the guard's `recovery` is pinned.
#[test]
fn r93_the_orphan_refusal_is_the_pre_encryption_orphan_variant() {
    let dir = scratch("r93-variant");
    let db = dir.join("estate.sqlite");
    let aside = dir.join("estate.sqlite.pre-encryption");
    std::fs::write(&aside, ORPHAN_ASIDE_BYTES).unwrap();
    let backup = scratch_backup(&dir);

    for manifest in [None, Some(EstateManifestEncryption::Off)] {
        let error = EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup))
            .expect_err("a registered open beside an orphaned aside is refused");
        assert!(matches!(&error, EstateOpenPostureError::PreEncryptionOrphan { database, recovery }
            if database == &db && recovery == &aside.display().to_string()),
            "manifest {manifest:?}: {error:?}");
        assert_orphan_refusal_wrote_nothing(&dir, &db, &aside);
    }
}

/// T13, EstateEncryption Caller duty 12: a registered estate whose canonical
/// file is a zero-length regular file, with `estate.sqlite.pre-encryption`
/// beside it, is refused before any key call exactly as an absent canonical
/// name is. EstateEncryption's guard counts that empty file as missing, so the
/// aside is the only copy of the estate and a new estate minted at the
/// canonical path would bury it. The refusal names the aside, and it leaves the
/// empty file in place at length zero.
#[test]
fn t13_an_empty_estate_file_beside_an_aside_refuses_every_open_form_and_writes_nothing() {
    let dir = scratch("t13-empty-orphan");
    let db = dir.join("estate.sqlite");
    let aside = dir.join("estate.sqlite.pre-encryption");
    std::fs::write(&db, b"").unwrap();
    std::fs::write(&aside, ORPHAN_ASIDE_BYTES).unwrap();
    let backup = scratch_backup(&dir);
    let expected = orphan_refusal_text(&aside);

    // Registered and not declared plaintext: the open that would otherwise
    // treat the empty file as a new estate and mint a first key for it.
    let registered = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup));
    assert_eq!(registered.expect_err("a registered open beside an empty file and an aside is refused").to_string(), expected,
               "the registered open refuses with the R-93 text");
    assert_empty_orphan_refusal_wrote_nothing(&dir, &db, &aside);

    // The old form refuses the same way.
    let old_form = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup));
    assert_eq!(old_form.expect_err("the old form refuses too").to_string(), expected,
               "resolve_file refuses with the same R-93 text");
    assert_empty_orphan_refusal_wrote_nothing(&dir, &db, &aside);

    // A transient open is refused as well, as it is for an absent canonical name.
    let transient = EstateOpenPosture::resolve_file_with_key_origin(&db, false, None, Some(&backup));
    assert_eq!(transient.expect_err("a transient open beside an empty file and an aside is refused").to_string(), expected,
               "the transient open refuses with the same R-93 text");
    assert_empty_orphan_refusal_wrote_nothing(&dir, &db, &aside);
}

/// The T13 refusal is the `PreEncryptionOrphan` variant with the database and
/// the aside's path text, as the absent case is, and the empty canonical file
/// survives it unchanged.
#[test]
fn t13_the_empty_orphan_refusal_is_the_pre_encryption_orphan_variant() {
    let dir = scratch("t13-variant");
    let db = dir.join("estate.sqlite");
    let aside = dir.join("estate.sqlite.pre-encryption");
    std::fs::write(&db, b"").unwrap();
    std::fs::write(&aside, ORPHAN_ASIDE_BYTES).unwrap();
    let backup = scratch_backup(&dir);

    let error = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup))
        .expect_err("a registered open beside an empty file and an aside is refused");
    assert!(matches!(&error, EstateOpenPostureError::PreEncryptionOrphan { database, recovery }
        if database == &db && recovery == &aside.display().to_string()),
        "the refusal is PreEncryptionOrphan carrying the database and the aside's path text, got {error:?}");
    assert_empty_orphan_refusal_wrote_nothing(&dir, &db, &aside);
}
