import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// DerivationSyncStorageForwardingTests: openExisting, tableExists, schemaLedgerVersion and
// encryptionPending answered by the base, not the protocol default.

extension DerivationSyncStorageForwardingTests {

    /// The in-memory base holds `items` at the declared version, so its
    /// read-only registration succeeds; the protocol default throws `featureGated`.
    @Test("openExisting is the base's registration, not the protocol default")
    func openExistingIsTheBasesRegistration() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        try await wrapper.openExisting(schema: schema)
        #expect(base.calls == ["openExisting derivation-sync-storage-forwarding"], "the open reached the base")
    }

    /// The base answers true for `items` and false for an absent table; the
    /// protocol default throws `featureGated` for both.
    @Test("tableExists is the base's answer, not the protocol default")
    func tableExistsIsTheBasesAnswer() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        #expect(try await wrapper.tableExists("items"), "present table: the base's true")
        #expect(try await wrapper.tableExists("absent") == false, "absent table: the base's false")
        #expect(base.calls == ["tableExists items", "tableExists absent"], "both probes reached the base")
    }

    /// A never-opened base has no ledger and answers `.absent`; an opened base
    /// answers `.version(1)` for the declared kit and `.version(0)` for a kit
    /// it holds no row for. The protocol default throws
    /// `featureGated("schemaLedgerVersion")` for all three, so each value
    /// below is the base's answer.
    @Test("schemaLedgerVersion(for:) is the base's answer, not the protocol default")
    func schemaLedgerVersionIsTheBasesAnswer() async throws {
        let unopened = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let unopenedWrapper: any Storage = DerivationSyncStorage(wrapping: unopened, sourceAccess: { _, _ in true })
        #expect(try await unopenedWrapper.schemaLedgerVersion(for: schema.kitID) == .absent,
                "never-opened base: the base's .absent")
        #expect(unopened.calls == ["schemaLedgerVersion derivation-sync-storage-forwarding"],
                "the read reached the base")

        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        #expect(try await wrapper.schemaLedgerVersion(for: schema.kitID) == .version(1),
                "declared kit: the base's .version(1)")
        #expect(try await wrapper.schemaLedgerVersion(for: "unknown-kit") == .version(0),
                "kit with no row: the base's .version(0), not .absent")
        #expect(base.calls == ["schemaLedgerVersion derivation-sync-storage-forwarding",
                               "schemaLedgerVersion unknown-kit"], "both reads reached the base")
    }

    @Test("encryptionPending is the base's answer, not the protocol default")
    func encryptionPendingIsTheBasesAnswer() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        #expect(wrapper.encryptionPending, "the wrapper returns the base's true, not the default false")
        #expect(base.calls == ["encryptionPending"], "the read reached the base")
    }

}
