// StorageFactory.swift

import PersistenceKit

/// Backend factory: each backend's test target supplies one.
public typealias StorageFactory = @Sendable () async throws -> any Storage
