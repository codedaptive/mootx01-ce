import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    func allTunnels(in handle: EstateHandle) async throws -> [Tunnel] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.allTunnels()
    }
}
