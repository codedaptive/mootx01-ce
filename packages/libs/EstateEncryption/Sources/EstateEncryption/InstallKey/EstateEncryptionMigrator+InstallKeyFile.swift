// Three public symbols, the install key file's size, name and URL, stay together: they describe one file.

import Foundation

extension EstateEncryptionMigrator {
    // WHY THE FILE CUSTODY IS FENCED
    // On macOS the Swift product keeps its database key in the Keychain
    // (PersistenceKit's KeychainKeyStore, R-12 K-8). The file key (in Custody/) is the
    // only other path. It is meant for scratch estates, which a caller converts
    // and then deletes, and a Keychain item per database would be both an
    // approval prompt and durable residue. So every function that reads or writes a key file sits
    // behind MOOTX01_HARNESS_KEYFILE and is absent from shipping builds;
    // nothing in the shipping product defines the condition. One reader
    // is unfenced: `readNoFollow`, a generic no-follow read with no key-specific
    // logic, which the R-78 scan also uses. The key readers that call it are
    // fenced.
    //
    // The constants, the key URL, the backup record naming and the error
    // descriptions are unfenced: they are pure, carry no key material, and
    // that lets the default test lane cover them. The R-78 encrypted-estate
    // scan (`encryptedEstate(in:)`, public) and its read helpers (`readNoFollow`,
    // `osErrorText`) are unfenced too. The scan reads the estate manifest and
    // lists the directory; it holds no key material, and a caller built without
    // the flag can use it to refuse a key mint over an encrypted estate.
    //
    // THE CUSTODY RULES (R-12). This list is partial: K-5 differs by port, and
    // SPEC § 8.1 holds the full set, K-1 to K-10.
    //   K-1 a key that exists is never regenerated.
    //   K-2 nothing at the key path is ever deleted, replaced or followed; only
    //       an ABSENT path is written: a 0600 temp is hard-linked to it, which
    //       fails on any entry (`createKeyFile`). There is no fallback: where
    //       the key directory cannot hold a hard link, the create refuses with
    //       `installKeyUnavailable`, detail `InstallKeyPhrase.keyLinksUnsupported`.
    //       Two exceptions: `removeInstallKey` only when the estate itself is
    //       removed (R-33), and `repairInstallKey` replacing only a regular file of
    //       the wrong length from this directory's backup (ruling R-79, ruling
    //       R-200 and ruling R-237).
    //   K-3 a link, directory or other non-regular entry at the key path is a
    //       loud `installKeyPathOccupied`, whatever the backup holds.
    //   K-4 loading never creates a key; the first key is an explicit create.
    //   K-6 unreadable key + good backup → use the backup, leave the file
    //       alone; absent key + good backup → recreate the file from it.
    //   K-7 neither readable → `installKeyUnrecoverable` with the fix-it text.

    /// Length of an install key in bytes.
    public static let installKeyByteCount = 32

    /// Filename of the install key beside the databases it opens.
    public static let installKeyFileName = "db.key"

    /// Folder name of the directory-form backup under the user's home.
    static let installKeyBackupFolderName = ".mootx01-key-backup"

    /// URL of the install key file for databases held in `directory`.
    public static func installKeyURL(inDirectory directory: URL) -> URL {
        directory.appendingPathComponent(installKeyFileName)
    }
}
