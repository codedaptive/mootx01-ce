import Testing
@testable import CorpusKit

extension InvertedIndexStoreTests {
    @Test("Shared stores follow storage identity without retaining the store")
    func sharedStoreIdentityAndLifetime() async throws {
        let storage = try await makeStorage(.inMemory)
        let otherStorage = try await makeStorage(.inMemory)
        defer {
            Task {
                await storage.close()
                await otherStorage.close()
            }
        }

        weak var released: InvertedIndexStore?
        do {
            let first = try InvertedIndexStore.shared(storage: storage)
            let again = try InvertedIndexStore.shared(storage: storage)
            let opened = try await InvertedIndexStore.openForStorage(storage: storage)
            let other = try InvertedIndexStore.shared(storage: otherStorage)
            #expect(first === again)
            #expect(first === opened)
            #expect(first !== other)
            released = first
        }
        #expect(released == nil)
        let reopened = try await InvertedIndexStore.openForStorage(storage: storage)
        let sharedAgain = try InvertedIndexStore.shared(storage: storage)
        #expect(reopened === sharedAgain)
    }
}
