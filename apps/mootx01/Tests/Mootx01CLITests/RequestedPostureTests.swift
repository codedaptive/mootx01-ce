#if os(macOS)
import GeniusLocusKit
import MootEstateOpen
import Testing

@Suite("RequestedPosture")
struct RequestedPostureTests {
    private struct KeyUnavailable: Error, CustomStringConvertible {
        let description = "keychain locked"
    }

    private static let failures: [(String, any Error, String, String)] = [
        ("serve", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile, "fallback",
         "mootx01 serve: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("serve", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile, "fallback",
         "mootx01 serve: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("serve", KeyUnavailable(), "mootx01 serve fatal: estate encryption posture unavailable",
         "mootx01 serve fatal: estate encryption posture unavailable: keychain locked"),
        ("dream", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile, "fallback",
         "mootx01 dream: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("dream", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile, "fallback",
         "mootx01 dream: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("dream", KeyUnavailable(), "mootx01 dream fatal: estate encryption key unavailable",
         "mootx01 dream fatal: estate encryption key unavailable: keychain locked"),
        ("drain", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile, "fallback",
         "mootx01 drain: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("drain", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile, "fallback",
         "mootx01 drain: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("drain", KeyUnavailable(), "mootx01 drain fatal: estate encryption key unavailable",
         "mootx01 drain fatal: estate encryption key unavailable: keychain locked"),
        ("reindex", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile, "fallback",
         "mootx01 reindex: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("reindex", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile, "fallback",
         "mootx01 reindex: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("reindex", KeyUnavailable(), "mootx01 reindex: estate encryption key unavailable",
         "mootx01 reindex: estate encryption key unavailable: keychain locked"),
    ]

    @Test("only posture mismatches replace the command's failure line", arguments: failures)
    func failureLine(command: String, error: any Error, prefix: String, expected: String) {
        #expect(RequestedPosture.failureLine(command: command, error, otherwise: "\(prefix): \(error)") == expected)
    }

    @Test("shared estate refusals name the calling command", arguments: [
        ("status", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile,
         "mootx01 status: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("models install", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile,
         "mootx01 models install: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("preference", EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile,
         "mootx01 preference: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture. If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."),
        ("drain", EstateOpenPosture.PostureMismatch.plaintextDeclaredOnNonPlaintextFile,
         "mootx01 drain: estate posture refused: the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). The declaration is left in place: a plaintext declaration is cleared only over a plaintext or absent database file."),
        ("serve", EstateOpenPosture.PostureMismatch.keyHeldForAbsentLegacyDatabase,
         "mootx01 serve: estate posture refused: the legacy estate's database file is absent or empty, but a key is held for it. The legacy estate is left where it is and no new key is minted: restore the legacy database file before the estate is opened."),
        ("facts", EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile,
         "mootx01 facts: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
    ])
    func refusalLine(command: String, mismatch: EstateOpenPosture.PostureMismatch, expected: String) {
        #expect(RequestedPosture.refusalLine(command: command, mismatch) == expected)
    }
}
#endif
