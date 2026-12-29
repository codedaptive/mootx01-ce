// codechi:test zit
//! How the owner-only private-files step's failures and refusals render, and whether a rerun can clear them.

use std::io;
use std::path::PathBuf;

use super::{EstateStep, StepCause, StepRefusal, UpgradeFailure};

/// A private file the owner-only pass could not restrict fails the upgrade
/// as the `owner-only-private-files` step, naming the file and the error,
/// with the rerun advice.
#[test]
fn an_owner_only_failure_renders_the_step_path_and_error() {
    let failure = super::super::upgrade_owner_only_private_files::OwnerOnlyFileFailure {
        path: PathBuf::from("/estate/db.key"),
        source: io::Error::new(io::ErrorKind::PermissionDenied, "access denied"),
    };
    assert_eq!(
        UpgradeFailure::EstateStep { step: EstateStep::OwnerOnlyPrivateFiles, cause: StepCause::owner_display(failure) }
            .to_string(),
        "upgrade estate step owner-only-private-files failed: /estate/db.key: access denied. Run `mootx01 upgrade` to retry."
    );
}
/// A private file another account owns refuses the owner-only pass with the
/// contract's exact text, and the advice to run as the owner replaces the
/// rerun advice (S-568).
#[test]
fn a_private_file_owned_by_another_account_renders_the_owner_refusal() {
    let failure = UpgradeFailure::EstateStep {
        step: EstateStep::OwnerOnlyPrivateFiles,
        cause: StepCause::Refused(StepRefusal::NotOwnedByRunner { path: PathBuf::from("/estate/db.key") }),
    };
    assert_eq!(failure.to_string(),
        "upgrade estate step owner-only-private-files failed: refused: /estate/db.key belongs to another account, not the one running this upgrade; nothing was changed. Run `mootx01 upgrade` as the account that owns the estate.");
}
#[test]
fn volume_without_access_lists_refusal_displays_contract_text_and_cannot_be_retried() {
    let refusal = StepRefusal::VolumeKeepsNoAccessLists { path: PathBuf::from("/estate/db.key") };
    assert_eq!(refusal.to_string(),
        "refused: /estate/db.key is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).");
    let cause = StepCause::Refused(refusal);
    assert!(!cause.rerun_can_clear());
}

#[test]
fn volume_without_access_lists_failure_displays_no_retry_suffix() {
    let cause = StepCause::Refused(StepRefusal::VolumeKeepsNoAccessLists {
        path: PathBuf::from(r"C:\estate\db.key"),
    });
    assert_eq!(UpgradeFailure::EstateStep { step: EstateStep::OwnerOnlyPrivateFiles, cause }.to_string(),
        r"upgrade estate step owner-only-private-files failed: refused: C:\estate\db.key is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).");
}

#[test]
fn redirected_refusal_displays_contract_text_and_cannot_be_retried() {
    let refusal = StepRefusal::Redirected { path: PathBuf::from("/estate/db.key") };
    assert_eq!(refusal.to_string(),
        "refused: /estate/db.key is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.");
    let cause = StepCause::Refused(refusal);
    assert!(!cause.rerun_can_clear());
}

#[test]
fn redirected_failure_displays_no_retry_suffix() {
    let cause = StepCause::Refused(StepRefusal::Redirected {
        path: PathBuf::from(r"C:\estate\db.key"),
    });
    assert_eq!(UpgradeFailure::EstateStep { step: EstateStep::OwnerOnlyPrivateFiles, cause }.to_string(),
        r"upgrade estate step owner-only-private-files failed: refused: C:\estate\db.key is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.");
}
