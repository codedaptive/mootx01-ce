// EstateOpenPosture.swift
//
// ONE decision, beside the estate catalog, for every process that opens an
// estate: the at-rest posture the estate's file requires and the key that goes
// with it. serve, drain, dream, upgrade, db, the resident daemon and the app
// all route through here, so they cannot drift apart on encryption.
//
// THE RULE — DO NOT FORCE THE FLIP
// An existing plaintext estate must keep opening. Migration to encryption is a
// separate user-initiated step (`mootx01 upgrade`), never implicit. So:
//
//   file absent or empty, aside present      → refuse (R-93), create nothing
//   file absent/empty, own manifest encrypted,
//     no custody key found                   → refuse, create nothing, whatever
//                                               siblings exist
//   file absent, manifest declares plaintext → open plaintext, create plaintext
//   file absent, otherwise                    → load the existing key, or create
//                                               the FIRST key; create encrypted
//   file present, ciphertext                  → load the EXISTING key; FAIL CLOSED
//                                               with the Keychain's fix-it when it
//                                               is missing, never create one
//   file present, plaintext                   → open plaintext, unchanged; a key
//                                               for it means encryption pending
//   transient estate (not a catalog record)   → plaintext only; ciphertext is
//                                               refused, key or no key
//
// OTHER LINKS (R-55, EstateEncryption Caller duty 9)
// Before any of the above, and before the harness key file, a zero-length
// estate file that another name also links to is refused with
// `Error.estateFileHasOtherLinks`. EstateEncryption classifies it ciphertext
// and carries no reason, so `isEmptyFileWithOtherLinks` checks the link count
// itself to word the refusal. Taking the ciphertext branch would hand its key to SQLCipher, and
// SQLite would create a keyed estate in a file the other name also reaches.
//
// PRE-ENCRYPTION ORPHAN (R-93, EstateEncryption Caller duty 12)
// Before any of the above, and before the harness key file, an estate file that is
// absent, or is a zero-length regular file, while its `<estate>.pre-encryption` aside
// is present, is refused with `Error.preEncryptionOrphan`. A failed swap left the
// plaintext original in the aside. The absent and zero-length branches would create a
// new estate at the canonical path beside the only copy of the old one; the refusal
// stops that before any key is minted. A zero-length file with other links never gets
// here: the R-55 check above refuses it first. A symbolic link at the canonical path
// is not a regular file and is not refused here. It is thrown for every record kind,
// nothing is written, and the text is the library's
// (`EstateEncryptionMigrator.MigrationError.preEncryptionOrphan`).
//
// The file's header decides the posture, never the key's presence (R-32).
//
// The manifest is a gate, not a hint. `resolveWithKeyOrigin(for:)` reads the record's
// `estate.json` for its declaration (absent, encrypted, plaintext or off), and
// `resolveWithKeyOrigin(databaseURL:registered:manifest:)` with a nil manifest reads the
// `estate.json` in the file's own directory the same way. A manifest the catalog refuses
// (unknown key, foreign name, a linked estate directory, a symlinked estate file)
// refuses the open with `Error.manifestRefused` rather than being read as "no
// declaration". A non-nil manifest argument is used as given for the decision; the key
// effects still refuse while the directory's manifest declares off (a refused one is
// not off there). The URL key calls (`existingKey(databaseURL:)`, and
// `provideKeyWithOrigin(databaseURL:manifest:)` with a nil manifest) read the directory's
// manifest the same way before any Keychain read: off refuses with
// `Error.estateEncryptionOff`, a refused one with `Error.manifestRefused`. The record
// forms judge their own estate.json under the record's name, never the directory's, so a
// renamed record is not refused for its directory's name. An absent manifest is not a
// refusal; the estate directory must not be a link, and the estate files that exist must be regular
// files inside it.
//
// The ciphertext branch has teeth. It must NOT mint a key when none is found:
// minting would hand SQLCipher a brand-new wrong key for a file already
// encrypted under a different one, and the open would fail in a way that looks
// like corruption. Worse, a caller that treated that as "no estate" could
// create a fresh plaintext file over the top. So the absent-file branch and the
// ciphertext branch use DIFFERENT key calls, deliberately: `provideKey` may
// create a first key and refuses to for a ciphertext file; `existingKey` only
// reads through custody (its probes, then loadKey, which never creates).
//
// WHICH CREATE CALL. `provideKey` (through `provideKeyWithOrigin`) mints through
// custody; production uses `KeychainKeyStore.createFirstKey()`, the no-directory
// form. After the read-only
// custody probes and the every-group read find no key, an absent or empty estate
// whose own manifest declares encryption is refused with
// `Error.encryptedManifestWithoutKey` before the mint. The record form's manifest
// refusal surfaces only at this point (`declaredAtMint`); its earlier off check ignores
// a refusal, so an existing key wins even over an unreadable manifest. The decision rests on the record's own manifest alone:
// sibling ciphertext does not change it. A fresh create has no manifest yet and still
// mints. With no manifest, Swift mints beside sibling ciphertext (R-102, point 1 is
// open), so the create call remains the no-directory form. The origin is reported
// alongside the key (R-102, point 3). When a duplicate item is found at the add
// (another process won the race, or a malformed item is there), that item is loaded
// and never replaced.
//
// KEY CUSTODY
// The public GLKEstateKeyCustody seam defaults to the Keychain conformer in
// production; tests pass in-memory custody so they save no Keychain item
// (S-324, R-326). Every call in a decision uses the same custody.
// Apple platforms hold the key as a Keychain generic-password item under
// `MootProductIdentity.Keychain.estateKeyService`, scoped per estate by hashing
// the estate's standardized path into the account name
// (`KeychainKeyStore.estateAccount`). The item is minted into the shared access
// group (`MootProductIdentity.Keychain.sharedAccessGroup`) so the app and a
// separately spawned server read one item; lookups probe the shared group first
// and then the default group, where estates created before the shared group
// existed keep their key. iOS has no separately spawned peer and no
// shared-group entitlement, so it mints into the default group.
//
// Only a REGISTERED estate (a catalog record) may hold a Keychain key. A
// transient estate never touches the Keychain, so a transient ciphertext file
// has no key it may use and is refused.
//
// HARNESS BUILDS (`MOOTX01_HARNESS_KEYFILE`)
// consult a key file beside the database before any of the above, for every
// record kind: the benchmark harness serves scratch estates it converted
// moments earlier. Absent from every shipping binary.
//
// FAIL CLOSED
// Every key path either returns 32 key bytes or throws. Nothing returns nil and
// nothing falls back to plaintext for a file that is not plaintext.
//
// Classification of the file comes from EstateEncryption's header read
// (`detectEstateFileState`): never guess by attempting an encrypted open.
//
// This file holds the `EstateOpenPosture` namespace; its cases, errors and
// calls live in `EstateOpenPosture+<name>.swift`.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

/// The at-rest open posture of an estate and the custody of its key.
public enum EstateOpenPosture {

    /// Number of key bytes SQLCipher is configured with.
    public static let keyByteCount = 32
}
