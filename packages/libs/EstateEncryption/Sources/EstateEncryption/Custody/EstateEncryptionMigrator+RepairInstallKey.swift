import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Explicitly restore the key held by this directory's backup record,
    /// without minting a key or changing the record (ruling R-79 and ruling R-200).
    /// This is the repair exception to K-2, beside removal under R-33.
    ///
    /// Checks run in this order; every refusal in the table writes nothing:
    ///
    /// | key path (`lstat`, never followed) | backup / supplied key | result |
    /// |-----------------------------------|-----------------------|--------|
    /// | link / directory / other | any | `installKeyPathOccupied` |
    /// | cannot be inspected | any | `installKeyUnavailable`, `inspect: <os text>` |
    /// | regular or absent | record absent / unusable | `installKeyUnavailable` naming the record, with its phrase |
    /// | regular or absent | record key differs from supplied key, including length | `installKeyBackupMismatch` |
    /// | absent | record key equals supplied key | recreate (`createKeyFile`: 0600 temp, no-replace link, no fallback; a folder that cannot hold a hard link refuses with `installKeyUnavailable`), `.recreated` |
    /// | regular, readable, 32 bytes, equal to supplied key | matching record | `.unchanged`, inode and mtime unchanged |
    /// | regular, readable, 32 bytes, different from supplied key | matching record | `installKeyBackupMismatch`, file untouched |
    /// | regular, cannot be read | matching record | `installKeyUnavailable` at the key path, detail `the key file cannot be read: <os text>`, file untouched, nothing staged (R-237) |
    /// | regular, readable, wrong length | matching record | replaced by rename of a 0600 temp, `.replaced` |
    ///
    /// A key file that cannot be read may hold a valid key that differs from the
    /// backup, and repair cannot see which, so it never replaces one: the user makes
    /// the file readable (repair then keeps, leaves or refuses it by its content) or
    /// moves it aside (repair then recreates it). `loadInstallKey` still returns the
    /// backup key for such a file (K-6).
    ///
    /// Backup folder and record validation are identical to `loadInstallKey` and
    /// precede the key-file read, even when that file already matches the key.
    /// Replacement stages and fsyncs the complete key in a `.db.key.repair-*` temp,
    /// makes a final `lstat` check, renames the temp over the key path, then fsyncs
    /// the directory. Each failure is reported by the step that fails:
    /// `installKeyUnavailable` with `repair: <os text>` for a create, chmod, write,
    /// fsync, close, `lstat` or rename failure; `installKeyUnavailable` with the
    /// detail `the key file changed during repair` when the entry is absent at the
    /// final check; `installKeyPathOccupied` when a link, directory or other entry
    /// is there. Once the temp exists, a failure up to and including the rename
    /// makes a best-effort unlink of it. An unlink that fails is ignored, so the
    /// temp stays. A directory-sync failure is `installKeyUnavailable` with
    /// `repair: <os text>`; it is reported even after rename installed the key, and
    /// that key stays in place.
    /// The final `lstat`/rename race remains: rename replaces an entry and never
    /// follows a link, but a concurrent change after the check is not observed.
    /// A crash before rename, or a failed unlink, can leave a `.db.key.repair-*`
    /// temp; removal counts it as directory contents and does not sweep it (SPEC § 8.6b).
    public static func repairInstallKey(
        _ key: Data, inDirectory directory: URL, backup: InstallKeyBackup
    ) throws -> InstallKeyRepair {
        try repairInstallKey(
            key, inDirectory: directory, backup: backup,
            publish: { temp, final in rename(temp, final) == 0 ? 0 : errno })
    }
}
#endif
