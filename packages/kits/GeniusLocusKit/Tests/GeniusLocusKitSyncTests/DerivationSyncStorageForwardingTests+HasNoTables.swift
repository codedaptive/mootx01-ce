import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// DerivationSyncStorageForwardingTests: the base's injected hasNoTables() answer or error reaching the
// caller through one forwarded call. The `hasNoTablesThrough` helper is in the Support file.

extension DerivationSyncStorageForwardingTests {

    /// The base's injected `true` reaches the caller unchanged, through one forwarded call.
    /// Without the forward, the protocol default throws `featureGated("hasNoTables")`:
    /// the answer assertion fails and the base records no call.
    @Test("has_no_tables_true_reaches_base_once")
    func has_no_tables_true_reaches_base_once() async {
        let base = RecordingStorage(
            base: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            hasNoTablesOutcome: .success(true))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let answer = await hasNoTablesThrough(wrapper)
        #expect((try? answer.get()) == true, "the wrapper returns the base's true; got \(answer)")
        #expect(base.calls == ["hasNoTables"], "the read reached the base exactly once")
    }

    /// The base's injected `false` reaches the caller unchanged, through one forwarded call.
    /// Without the forward, the default's thrown `featureGated` fails the answer assertion.
    @Test("has_no_tables_false_reaches_base_once")
    func has_no_tables_false_reaches_base_once() async {
        let base = RecordingStorage(
            base: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            hasNoTablesOutcome: .success(false))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let answer = await hasNoTablesThrough(wrapper)
        #expect((try? answer.get()) == false, "the wrapper returns the base's false; got \(answer)")
        #expect(base.calls == ["hasNoTables"], "the read reached the base exactly once")
    }

    /// The base's injected typed error reaches the caller as the same case and payload,
    /// through one forwarded call. The sentinel differs from the default's
    /// `featureGated("hasNoTables")`, so a missing forward fails the error assertion.
    @Test("has_no_tables_typed_error_reaches_base_once")
    func has_no_tables_typed_error_reaches_base_once() async {
        let sentinel = StorageError.backendError(underlying: "no-tables-forward-sentinel")
        let base = RecordingStorage(
            base: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            hasNoTablesOutcome: .failure(sentinel))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let answer = await hasNoTablesThrough(wrapper)
        var thrown: StorageError?
        if case let .failure(error) = answer { thrown = error as? StorageError }
        #expect(thrown == sentinel, "the wrapper propagates the base's error unchanged; got \(answer)")
        #expect(base.calls == ["hasNoTables"], "the read reached the base exactly once")
    }
}
