// CommunityEstateHost+SharedAccess.swift
// The estate host's shared access: the open handle, the resident storage, and whether the database file exists.

import Foundation
import MootDaemonProvider
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension CommunityEstateHost {

    // MARK: - Shared access

    /// The open handle, opening the estate first when needed.
    public func handle() async throws -> EstateHandle {
        _ = try await openEstate()
        guard let openHandle else { throw CommunityDaemonError.estateAbsent(record.databaseURL) }
        return openHandle
    }

    /// Existing resident storage for application composition; never sent to a client.
    public func residentStorage() async throws -> any Storage {
        _ = try await handle()
        guard let openStorage else { throw CommunityDaemonError.estateAbsent(record.databaseURL) }
        return openStorage
    }

    /// True when the record's database file exists. The lifecycle contract's
    /// CORE-01 gates read this: inspect never creates the file, and capture
    /// or review never create it as a side effect.
    public nonisolated var databaseExists: Bool {
        FileManager.default.fileExists(atPath: record.databaseURL.path)
    }
}
