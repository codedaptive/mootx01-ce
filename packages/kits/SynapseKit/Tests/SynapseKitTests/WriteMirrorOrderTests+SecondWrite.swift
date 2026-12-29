// WriteMirrorOrderTests+SecondWrite.swift
//
// The holder of the second write of WriteMirrorOrderTests gate 4
// (WriteMirrorOrderTests+OneLiveSlot.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - SecondWrite

/// The write gate 4 starts from inside the first write's mirror: holds its
/// task so the gate can await it, and records when it has finished.
actor SecondWrite {
    private var task: Task<Void, any Error>?
    private(set) var isDone = false

    func hold(_ task: Task<Void, any Error>) { self.task = task }
    func finish() { isDone = true }
    func wait() async throws { try await task?.value }
}
