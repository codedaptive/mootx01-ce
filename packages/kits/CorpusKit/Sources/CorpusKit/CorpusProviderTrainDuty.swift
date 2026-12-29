import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Synchronization

/// One outstanding request per provider generation. The job carries no content:
/// the drain uses the mounted engine's slots and canonical content source.
struct CorpusProviderTrainDuty: Sendable {
    static let stream = StreamID(rawValue: "corpus-provider-train")
    let queue: QueueKit

    // A transient sibling has no filename to reopen. Key it by the estate's
    // storage instance without keeping the estate itself alive.
    private struct Entry {
        weak var owner: (any Storage & AnyObject)?
        let sibling: InMemoryStorage
    }
    private static let siblings = Mutex<[ObjectIdentifier: Entry]>([:])

    static func transientSibling(for storage: any Storage) throws -> InMemoryStorage {
        let owner = try corpusStorageInstance(storage)
        return siblings.withLock { entries in
            entries = entries.filter { $0.value.owner != nil }
            let key = ObjectIdentifier(owner)
            if let entry = entries[key], entry.owner === owner { return entry.sibling }
            let sibling = InMemoryStorage(configuration: EstateConfiguration(
                estateID: storage.configuration.estateID, backend: .inMemory))
            entries[key] = Entry(owner: owner, sibling: sibling)
            return sibling
        }
    }

    func enqueue(token: String, now: Date) async throws {
        let id = JobID(rawValue: "provider-train:" + CorpusContentDigest.digest(token))
        func live() async throws -> Bool {
            try await queue.liveJobs(stream: Self.stream).contains { $0.id == id }
        }
        guard try await !live() else { return }

        // A marker is not an encode submission: keep the encode clock independent.
        var generator = HLCGenerator(nodeID: 0)
        let job = Job(id: id, streamID: Self.stream,
                      submittedAt: try sendHLC(&generator, now: EpochMillis.from(now)), payload: Data())
        for attempt in 0...1 {
            // A completed row still owns its key. Purge in bounded batches and
            // retry once if a competing sender completes between purge and send.
            while try await queue.purgeCompleted(stream: Self.stream, submittedBefore: .distantFuture, limit: 128) > 0 {}
            do {
                try await queue.send(job)
                return
            } catch QueueError.writeFailed(let cause) {
                guard case StorageError.duplicateKey = cause else { throw cause }
                if try await live() { return }
                if attempt == 1 { throw cause }
            }
        }
    }
}
