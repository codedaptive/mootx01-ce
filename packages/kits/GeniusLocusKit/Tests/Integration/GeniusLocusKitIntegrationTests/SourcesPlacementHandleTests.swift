import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct SourcesPlacementHandleTests {
    @Test(arguments: [false, true]) func sourcesPlacementEmptyIDs(_ closed: Bool) async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "sources-placement-handle")
        if closed {
            try await kit.close(handle)
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.sourcesPlacement(handle, ids: [])
            }
        } else {
            try await kit.quiesce(handle)
            let placement = try await kit.sourcesPlacement(handle, ids: [])
            #expect(placement.sources.isEmpty)
            #expect(placement.wings.isEmpty)
            #expect(placement.rooms.isEmpty)
            try await kit.close(handle)
        }
    }
}
