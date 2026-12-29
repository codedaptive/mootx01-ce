// DataRetentionTests.swift
//
// Tests for DataRetention: the uninstall remove-data decision matrix, the
// reinstall existing-database decision matrix, the filesystem inventory,
// and the apply actions with an injected mover (the suite never touches
// the real Trash). The matrices are the safety contract: every branch that
// can destroy data must be reachable only through an explicit human 'yes'
// or an explicit-flag automation pair. Parity is pinned to the Rust twins in
// commands/uninstall.rs and commands/install.rs (the retention code is in commands/uninstall/ and commands/install/).
// This file holds the suite and its helpers; the tests live in
// DataRetentionTests+<topic>.swift beside it.

import Testing
import Foundation
@testable import MootInstallerCore

@Suite("DataRetention")
struct DataRetentionTests {

    // MARK: - Helpers

    /// A prompt closure that must not be reached in the branch under test.
    func neverCalled() -> Bool {
        Issue.record("prompt must not be reached in this branch")
        return false
    }

    /// Lock-guarded recorder so a @Sendable Mover can collect what moved.
    final class MoveRecorder: @unchecked Sendable {
        private let lock = NSLock()
        private var names: [String] = []
        func record(_ name: String) {
            lock.lock()
            names.append(name)
            lock.unlock()
        }
        var moved: [String] {
            lock.lock()
            defer { lock.unlock() }
            return names
        }
    }

    func makeDataDir(_ tag: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-retention-\(tag)-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}
