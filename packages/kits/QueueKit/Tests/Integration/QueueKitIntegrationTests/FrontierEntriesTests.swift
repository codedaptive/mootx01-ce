import Testing
import Foundation
import SubstrateTypes
import QueueKit
import QueueKitSharedTestSupport

@Suite("FilesystemBackend directory listing: missing is empty, unlistable is backendUnavailable")
struct FrontierEntriesTests {

    @Test("directory listing outcome per operation", arguments: curListingRows)
    func curListingOutcome(row: CurListingRow) async throws {
        let root = try makeQueueRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let backend = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let directory = root.appendingPathComponent(row.directory)
        try FileManager.default.removeItem(at: directory)
        if row.state == .regularFile {
            try Data("not a directory".utf8).write(to: directory)
        }

        #expect(await run(row.operation, on: backend) == row.expected)
    }
}
