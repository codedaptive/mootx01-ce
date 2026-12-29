import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Estate convergence adversarial matrices: shared fixtures
//
// The scratch directory, fixed identities, injected clock and migrator harness
// shared by the estate convergence suites (MintLicenseBindingTests through
// ConvergenceDigestTests).
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.

// MARK: Shared scratch + fixed identities

/// A per-test scratch directory with hygiene-compatible permissions (0o700).
///
/// A class, not a struct, so `deinit` removes the directory when the owning
/// test's last reference goes away. That covers return, throw and failed
/// `#expect` alike. The explicit `remove()` calls remain as idempotent early
/// cleanup; removing an absent path is a no-op under `try?`.
final class ConvergenceScratch: Sendable {
    let url: URL
    init() throws {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("macd2c2-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: url, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
    }
    func remove() { try? FileManager.default.removeItem(at: url) }
    deinit { remove() }
}

let fixedRoot = [UInt8](repeating: 0x42, count: 32)
let estateA = UUID(uuidString: "BBBBBBBB-0000-4000-8000-00000000000A")!
let fixedGenerations = ProviderGenerations(credential: 3, provider: 5, descriptor: 7)

func fixedClock(_ value: UInt64) -> ProviderClock { { value } }

/// A verified census identity for golden vectors.
func identity(_ uuid: UUID, schema: UInt64 = 4) -> CensusIdentity {
    CensusIdentity(estateIdentifier: uuid, schemaVersion: schema, anchorCounts: ["drawers": 10, "kg_facts": 20])
}

// MARK: - 7. Migration state machine harness

struct MigratorHarness {
    let scratch: ConvergenceScratch
    let source: URL
    let canonical: URL
    let sourceAccess: FakeSourceAccess
    let files: FakeFileMigration
    let receipts: MigrationReceiptStore
    /// The injectable wrapper the migrator actually uses.
    let crashingReceipts: CrashingReceiptStore
    /// The one-use grant envelope this transaction consumed (a stand-in file
    /// with non-secret bytes; the machine must remove it and verify absence).
    let grantMaterial: URL
    let handle: ProviderLockHandle

    init() throws {
        scratch = try ConvergenceScratch()
        source = scratch.url.appendingPathComponent("legacy/mootx01.sqlite")
        canonical = scratch.url.appendingPathComponent("canonical/estate.sqlite")
        try FileManager.default.createDirectory(
            at: source.deletingLastPathComponent(), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        try Data("legacy-estate-bytes".utf8).write(to: source)
        sourceAccess = FakeSourceAccess(identity: identity(estateA))
        files = FakeFileMigration()
        receipts = MigrationReceiptStore(
            fileURL: scratch.url.appendingPathComponent("migration-receipt.v1.json")
        )
        crashingReceipts = CrashingReceiptStore(inner: receipts)
        grantMaterial = scratch.url.appendingPathComponent("migration-grant.v1.json")
        try Data(#"{"proof":"stand-in envelope"}"#.utf8).write(to: grantMaterial)
        handle = try ProviderLock.acquire(
            at: scratch.url.appendingPathComponent("provider.lock"), context: .production
        )
    }

    func migrator(keyTransition: KeyTransition = .escrowedExistingKey) -> DefaultEstateMigrator {
        DefaultEstateMigrator(
            source: sourceAccess, files: files, receipts: crashingReceipts,
            lockProof: handle.proof,
            installationRoot: fixedRoot,
            transaction: MigrationTransaction(
                transactionIdentifier: UUID(uuidString: "EEEEEEEE-0000-4000-8000-000000000001")!,
                sourceClass: .sandboxedPro,
                sourceURL: source, canonicalURL: canonical,
                incomingDirectory: scratch.url.appendingPathComponent("incoming"),
                quarantineDirectory: scratch.url.appendingPathComponent("quarantine"),
                backupDirectory: scratch.url.appendingPathComponent("backup"),
                grantDigestHex: "aa" ,
                generations: fixedGenerations,
                staleAccepted: false,
                keyTransition: keyTransition,
                grantMaterialURL: grantMaterial
            ),
            clock: fixedClock(2_000)
        )
    }

    func teardown() {
        handle.release()
        scratch.remove()
    }
}
