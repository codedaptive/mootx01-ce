// EncryptingDirGuardTests.swift
//
// The encrypting-path directory guard's refusal text, contract vector T4, checked against the
// error built from a fixed path. It touches no file, so it is a unit test. The rest of the guard
// vectors (T1 to T11, W1 to W3, the R-243 swap tests and T4's migrate half) build real scratch
// files or a real SQLite estate and are in the integration group, in
// Tests/Integration/EstateEncryptionIntegrationTests/EncryptingDirGuardTests.swift. The Rust
// port's twin is `t04_refusal_message_is_pinned_verbatim`.
//
// Default lane, run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption

import EstateEncryption
import EstateEncryptionTestSupport
import Testing

private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("Encrypting path directory guard (contract T4, the refusal text)")
struct EncryptingDirGuardTests {

    /// T4. The refusal text is pinned verbatim: the literal is checked against the error built
    /// from a fixed path. The refusal `migrate` returns is checked by the integration test
    /// `t04MigrateReturnsThePinnedRefusal`.
    @Test("T4: the refusal message is pinned verbatim")
    func t04RefusalMessageIsPinnedVerbatim() {
        #expect(
            MigrationError.encryptingPathIsDirectory(path: "/tmp/x/estate.sqlite.encrypting").description
                == pinnedRefusal(for: "/tmp/x/estate.sqlite.encrypting"))
    }
}
