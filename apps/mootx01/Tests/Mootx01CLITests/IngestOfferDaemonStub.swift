import Foundation
import MootInstallerCore

struct IngestOfferDaemonStub: DaemonClient {
    var records: [HarnessMemoryRecord] = []
    var listMemoriesError: DaemonError?
    var reachable = true

    func fileMemory(location: String, content: String, subject: String, eventTime: Date, kind: String?) async throws -> Bool {
        true
    }

    func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord] {
        if let listMemoriesError { throw listMemoriesError }
        return records
    }

    func getMemory(id: String) async throws -> HarnessMemoryRecord? {
        nil
    }

    func ping() async -> Bool {
        reachable
    }
}
