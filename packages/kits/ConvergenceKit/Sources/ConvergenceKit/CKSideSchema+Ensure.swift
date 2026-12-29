// CKSideSchema+Ensure.swift
//
// The public side-schema entry point: ensure(storage:).

import Foundation
import PersistenceKit

extension CKSideSchema {

    // MARK: - Public ensure

    public static func ensure(storage: any Storage) async throws {
        try await storage.open(schema: declaration)
    }
}
