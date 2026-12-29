// MockDaemonClient.swift
//
// The DaemonClient test double the Harness Memory Mode suites share.
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

/// Test double for DaemonClient. Records all calls and returns preset responses.
final class MockDaemonClient: DaemonClient, @unchecked Sendable {

    // Recorded calls
    var filedMemories: [(location: String, content: String, subject: String, eventTime: Date, kind: String?)] = []
    var listedPrefixes: [String] = []
    var gottenIds: [String] = []
    var pingCount = 0

    // Preset responses
    var pingResult = true
    var fileMemoryResult = true
    var fileMemoryError: Error? = nil
    var listMemoriesResult: [HarnessMemoryRecord] = []
    var listMemoriesError: Error? = nil
    /// Records answered by `getMemory(id:)`; an id absent here answers nil (unknown).
    var getMemoryResult: [String: HarnessMemoryRecord] = [:]
    var getMemoryError: Error? = nil

    func ping() async -> Bool {
        pingCount += 1
        return pingResult
    }

    func fileMemory(
        location: String, content: String, subject: String, eventTime: Date, kind: String?
    ) async throws -> Bool {
        if let err = fileMemoryError { throw err }
        filedMemories.append((location: location, content: content, subject: subject, eventTime: eventTime, kind: kind))
        return fileMemoryResult
    }

    func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord] {
        if let err = listMemoriesError { throw err }
        listedPrefixes.append(locationPrefix)
        return listMemoriesResult.filter { $0.location.hasPrefix(locationPrefix) }
    }

    func getMemory(id: String) async throws -> HarnessMemoryRecord? {
        if let err = getMemoryError { throw err }
        gottenIds.append(id)
        return getMemoryResult[id]
    }
}
