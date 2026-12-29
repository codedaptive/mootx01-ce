// codechi:test zit
use super::owner_only_pass_step_cause;
use super::super::owner_only_pass_error::OwnerOnlyPassError;
use super::super::upgrade::{StepCause, StepRefusal};
use super::super::upgrade_owner_only_private_files::OwnerOnlyFileFailure;
use std::io;
use std::path::PathBuf;

#[test]
fn file_failure_remains_an_owner_cause_with_path_and_source() {
    let cause = owner_only_pass_step_cause(OwnerOnlyPassError::File(OwnerOnlyFileFailure {
        path: PathBuf::from("/estate/db.key"),
        source: io::Error::new(io::ErrorKind::PermissionDenied, "access denied"),
    }));
    assert!(matches!(&cause, StepCause::Owner { cause, .. }
        if matches!(cause.as_ref().as_any().downcast_ref::<OwnerOnlyFileFailure>(),
            Some(failure) if failure.path == PathBuf::from("/estate/db.key"))));
    assert_eq!(cause.to_string(), "/estate/db.key: access denied");
}

#[test]
fn ownership_refusal_preserves_variant_path_and_text() {
    let cause = owner_only_pass_step_cause(OwnerOnlyPassError::NotOwnedByRunner {
        path: PathBuf::from("/estate/db.key"),
    });
    assert!(matches!(&cause, StepCause::Refused(StepRefusal::NotOwnedByRunner { path })
        if path == &PathBuf::from("/estate/db.key")));
    assert_eq!(cause.to_string(),
        "refused: /estate/db.key belongs to another account, not the one running this upgrade; nothing was changed. Run `mootx01 upgrade` as the account that owns the estate.");
}

#[test]
fn redirected_refusal_preserves_variant_path_and_text() {
    let cause = owner_only_pass_step_cause(OwnerOnlyPassError::Redirected {
        path: PathBuf::from("/estate/db.key"),
    });
    assert!(matches!(&cause, StepCause::Refused(StepRefusal::Redirected { path })
        if path == &PathBuf::from("/estate/db.key")));
    assert_eq!(cause.to_string(),
        "refused: /estate/db.key is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.");
}

#[test]
fn volume_refusal_preserves_variant_path_and_text() {
    let cause = owner_only_pass_step_cause(OwnerOnlyPassError::VolumeKeepsNoAccessLists {
        path: PathBuf::from("/estate/db.key"),
    });
    assert!(matches!(&cause, StepCause::Refused(StepRefusal::VolumeKeepsNoAccessLists { path })
        if path == &PathBuf::from("/estate/db.key")));
    assert_eq!(cause.to_string(),
        "refused: /estate/db.key is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).");
}
