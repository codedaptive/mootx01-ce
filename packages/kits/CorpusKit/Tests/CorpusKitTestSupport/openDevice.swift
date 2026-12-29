import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite

public func openDevice(at url: URL) async throws -> Device {
    let storage = try await runBlockingTestWork {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
    }
    let corpus = try await Corpus(storage: storage)
    return Device(url: url, storage: storage, corpus: corpus)
}
