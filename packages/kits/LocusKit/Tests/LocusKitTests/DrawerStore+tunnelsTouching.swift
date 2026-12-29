// DrawerStore+tunnelsTouching.swift: the test-only DrawerStore helper that lists the tunnels touching one drawer.

import Foundation
import Testing
import SubstrateKernel
@testable import LocusKit

extension DrawerStore {

    /// Fetch all non-tombstoned tunnels touching `drawerID` (as source or target).
    /// Test-only helper layered on the public `allTunnels()` surface.
    func tunnelsTouching(_ drawerID: String) async throws -> [Tunnel] {
        let all = try await allTunnels()
        return all.filter { $0.sourceDrawerId == drawerID || $0.targetDrawerId == drawerID }
    }
}
