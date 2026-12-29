import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    func allDrawers(in handle: EstateHandle) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.allDrawers()
    }

    func allDrawers(in handle: EstateHandle, limit: Int?) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.allDrawers(limit: limit)
    }
}
