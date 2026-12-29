use super::*;

/// The restored-key notice for a key with this origin, or `None` when nothing was
/// restored. `RecreatedFromBackup` found no `db.key` and wrote one from the backup
/// record (`KEY_RESTORED_NOTICE`). `RestoredFromBackup` reports a wrong-length file
/// repaired from its backup (`KEY_UNUSABLE_NOTICE`). EstateEncryption's repair
/// refuses an unreadable file, leaving it as found (R-237); no origin is returned.
/// A key read from `db.key` and a freshly minted key are not a restore, so neither
/// prints a notice.
pub(crate) fn key_restored_notice(origin: KeyOrigin) -> Option<&'static str> {
    match origin {
        KeyOrigin::Loaded(InstallKeySource::RecreatedFromBackup) => Some(KEY_RESTORED_NOTICE),
        KeyOrigin::Loaded(InstallKeySource::RestoredFromBackup) => Some(KEY_UNUSABLE_NOTICE),
        KeyOrigin::Loaded(InstallKeySource::KeyFile) | KeyOrigin::Minted => None,
    }
}
