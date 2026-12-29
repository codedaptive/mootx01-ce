// SharedVectorStoreTests: foreign sidecar tests. The suite and its traits are declared in SharedVectorStoreTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

extension SharedVectorStoreTests {
    // MARK: - T4
    /// A storage whose held VectorStore was opened with a foreign sidecar must
    /// refuse a Corpus opener: the Corpus default sidecar is `<estate>.vectors.vec`,
    /// and `VectorStore.shared` throws `storeConfigurationMismatch`, which CorpusKit
    /// maps to `invalidConfiguration` before returning the Corpus. The Corpus init
    /// must consult the registry; an init that skipped it would throw nothing.
    @Test func corpusOpenRefusesStorageHoldingForeignSidecarStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let squatter = try holdForeignSidecarStore(on: storage)

        let caught = await errorThrown {
            _ = try await Corpus(storage: storage, model: .deterministic)
        }
        expectInvalidConfiguration(caught, opener: "Corpus init")
        withExtendedLifetime(squatter) {}
    }

    /// The same refusal for a standalone engine: a storage already holding a
    /// VectorStore with a foreign sidecar must make `CorpusContentEngine(standaloneOn:)`
    /// throw `invalidConfiguration` before the engine is returned. This is the
    /// engine-opener counterpart of the Corpus case above.
    @Test func engineOpenRefusesStorageHoldingForeignSidecarStore() async throws {
        let storage = try openStorage(at: scratchDatabaseURL())
        let squatter = try holdForeignSidecarStore(on: storage)

        let caught = await errorThrown {
            _ = try await CorpusContentEngine(
                standaloneOn: storage, models: [.deterministic])
        }
        expectInvalidConfiguration(caught, opener: "standalone engine init")
        withExtendedLifetime(squatter) {}
    }

    // MARK: - T6
    /// A value-type Storage has no instance identity to key the registry on. The Corpus
    /// init and the standalone engine init both refuse it with `invalidConfiguration`
    /// before any store is taken.
    @Test func valueTypeStorageIsRefusedByEveryOpener() async throws {
        let inner = try openStorage(at: scratchDatabaseURL())
        let storage = ValueStorage(inner: inner)

        let corpusError = await errorThrown {
            _ = try await Corpus(storage: storage, model: .deterministic)
        }
        expectInvalidConfiguration(corpusError, opener: "Corpus init over a struct Storage")

        let engineError = await errorThrown {
            _ = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        }
        expectInvalidConfiguration(
            engineError, opener: "standalone engine init over a struct Storage")
    }
}
