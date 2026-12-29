// EstateDatabaseIdentity.swift
//
// The identity a NewEstateDatabase token is bound to (EstateDatabaseClassifier.swift).

import Foundation
import PersistenceKit

/// The database a storage reaches, as its configuration names it:
/// - SQLite: the database path, its parent directory resolved through symbolic
///   links (`realpath`), joined with the path's last component. The last
///   component is not resolved: `sqliteFile(at:)` refuses a link there. A
///   parent that cannot be resolved throws `EstateFormatError.storage`.
/// - PostgreSQL: the connection string, exactly as configured.
/// - InMemory: the configured `estateID`, the only name an in-memory database has.
enum EstateDatabaseIdentity: Sendable, Hashable {
    case sqlite(String)
    case postgresql(String)
    case inMemory(UUID)

    /// The identity of the database `storage` is configured for. A wrapper
    /// storage forwards its base's configuration, so it has its base's identity.
    init(of storage: any Storage) throws {
        switch storage.configuration.backend {
        case let .sqlite(url, _): self = try .sqlite(at: url)
        case let .postgresql(connectionString, _, _, _): self = .postgresql(connectionString)
        case .inMemory: self = .inMemory(storage.configuration.estateID)
        }
    }

    /// The identity of the SQLite database at `url`.
    static func sqlite(at url: URL) throws -> EstateDatabaseIdentity {
        let parent = url.deletingLastPathComponent().path
        guard let resolved = realpath(parent, nil) else {
            // errno is read straight after the failing call: any later call may
            // overwrite it.
            let code = errno
            throw EstateFormatError.storage(
                reason: "cannot resolve the parent directory of the database path \(url.path): \(String(cString: strerror(code)))")
        }
        defer { free(resolved) }
        return .sqlite(URL(fileURLWithPath: String(cString: resolved))
            .appendingPathComponent(url.lastPathComponent).path)
    }
}
