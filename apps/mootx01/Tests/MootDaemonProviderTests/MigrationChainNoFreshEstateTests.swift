// MigrationChainNoFreshEstateTests.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
// Shared harness: SchemaMigrationChainHarness.swift. The invariants this chain
// asserts are listed in SchemaMigrationChainSupport.swift.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Suite 3: Invariant I-C — no fresh default estate

@Suite("Migration chain — I-C no fresh default estate (canonical UUID == source UUID)")
struct MigrationChainNoFreshEstateTests {

    /// Proves I-C: verifyReadOnlyOpen confirms the canonical UUID matches the
    /// source UUID; the migrator completes with .committed.
    ///
    /// Regression: if the canonical estate has a DIFFERENT UUID (e.g., a new
    /// estate was created instead of migrating the existing one), then
    /// verifyReadOnlyOpen would return a different CensusIdentity.estateIdentifier
    /// and the migrator would throw .identityMismatch — which this test
    /// verifies via the negative arm below.
    @Test("migration completes committed when canonical has same estate UUID as source")
    func committedWhenIdentityMatches() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        let outcome = try await h.migrator().run()

        #expect(outcome == .committed,
                "matching UUID → .committed; any other outcome would indicate the identity check is not exercised")
        #expect(FileManager.default.fileExists(atPath: h.canonical.path),
                "canonical must exist after .committed")
    }

    /// Proves I-C negative: the migrator throws identityMismatch when
    /// verifyReadOnlyOpen returns a different estate UUID — the "fresh default
    /// estate" evasion path is structurally refused.
    ///
    /// Regression: if the migrator removed the .identityMismatch check, this
    /// test would succeed instead of throwing — allowing a fresh estate to
    /// replace the migrated one silently.
    @Test("identityMismatch is thrown when verifyReadOnlyOpen returns a different estate UUID")
    func throwsIdentityMismatchOnUUIDDrift() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        // Inject a mismatched identity with a DIFFERENT estate UUID.
        let freshUUID = UUID()
        h.sourceAccess.mismatchedIdentity = CensusIdentity(
            estateIdentifier: freshUUID,
            schemaVersion: chainSchemaVersion,
            anchorCounts: chainAnchorCounts
        )

        await #expect(
            throws: DaemonProviderError.migrationFault(.identityMismatch)
        ) {
            _ = try await h.migrator().run()
        }
        // The canonical must NOT exist: the rename happens AFTER
        // verifyReadOnlyOpen, so a failed identity check leaves no canonical.
        #expect(!FileManager.default.fileExists(atPath: h.canonical.path),
                "canonical must NOT exist after identityMismatch")
        #expect(FileManager.default.fileExists(atPath: h.source.path),
                "source must be retained after identityMismatch")
    }

    /// Proves I-C for schema version: the migrator also refuses if the schema
    /// version disagrees — a schema migration that silently uses the wrong
    /// schema version would expose I-C via this check.
    ///
    /// Regression: removing the identity equality check would allow a wrong
    /// schema version to pass, hiding a migration that produced the wrong
    /// estate format.
    @Test("identityMismatch is thrown when verifyReadOnlyOpen returns a wrong schema version")
    func throwsIdentityMismatchOnSchemaDrift() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        // Same estate UUID but wrong schema version.
        h.sourceAccess.mismatchedIdentity = CensusIdentity(
            estateIdentifier: chainEstateUUID,
            schemaVersion: chainSchemaVersion + 99,  // wrong version
            anchorCounts: chainAnchorCounts
        )

        await #expect(
            throws: DaemonProviderError.migrationFault(.identityMismatch)
        ) {
            _ = try await h.migrator().run()
        }
    }
}
