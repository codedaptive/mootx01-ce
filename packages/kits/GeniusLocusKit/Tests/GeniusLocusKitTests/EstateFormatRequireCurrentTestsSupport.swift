// EstateFormatRequireCurrentTestsSupport.swift
// The check and read outcomes, the estate-file snapshot, the call log and the run helpers EstateFormatRequireCurrentTests uses.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import GeniusLocusKitTestSupport

// MARK: - Outcome and estate-file snapshot

/// What `requireCurrent()` did. `refused` carries the typed error as thrown.
/// `unexpected` is any other error, which the contract does not allow.
enum CurrentCheckOutcome: Equatable {
    case accepted
    case refused(EstateFormatError)
    case unexpected(String)

    /// True for any `storage(reason:)` refusal, without inspecting its reason.
    /// The out-of-range vectors use `isOutOfRangeStorage` to check their wording.
    var isStorageRefusal: Bool {
        if case .refused(.storage) = self { return true }
        return false
    }

    /// True for the `storage(reason:)` refusal whose reason says a stored
    /// component is out of range.
    var isOutOfRangeStorage: Bool {
        if case let .refused(.storage(reason)) = self { return reason.contains("out of range") }
        return false
    }
}

/// What `readIfPresent()` did. `decoded` carries the stamp it returned, `nil`
/// for an unstamped estate. `refused` carries the typed error as thrown.
enum ReadOutcome: Equatable {
    case decoded(EstateFormatVersion?)
    case refused(EstateFormatError)
    case unexpected(String)

    /// True for the `storage(reason:)` refusal whose reason says a stored
    /// component is out of range.
    var isOutOfRangeStorage: Bool {
        if case let .refused(.storage(reason)) = self { return reason.contains("out of range") }
        return false
    }
}

/// The estate file and its `-wal`, by presence and bytes. A missing file is
/// `nil`, so a `-wal` that appears or disappears across the call is a difference.
/// The `-shm` is left out: it is SQLite's WAL index, rewritten by any reader.
struct EstateFiles: Equatable {
    let main: Data?
    let wal: Data?

    init(at url: URL) {
        main = FileManager.default.contents(atPath: url.path)
        wal = FileManager.default.contents(atPath: url.path + "-wal")
    }
}

// MARK: - Recording decorator over the real protocols

/// The calls a `CallRecordingStorage` saw, in order. A call is permitted only
/// when it is a read (`query`, `count`, `querySkipCorrupt`, a
/// `currentSchemaVersion` or `schemaLedgerVersion` lookup or a `tableExists`
/// catalog lookup) or the declaration registration `openExisting`. Every other
/// call is recorded as not permitted.
final class StorageCallLog: @unchecked Sendable {
    struct Entry: Equatable, Sendable {
        let name: String
        let permitted: Bool
    }

    private let lock = NSLock()
    private var recorded: [Entry] = []

    func record(_ name: String, permitted: Bool) {
        lock.lock()
        defer { lock.unlock() }
        recorded.append(Entry(name: name, permitted: permitted))
    }

    var entries: [Entry] {
        lock.lock()
        defer { lock.unlock() }
        return recorded
    }
}

// MARK: - Run helper

/// One run of the check, with what the recorder saw and the estate file before
/// and after the call.
struct CheckRun<Outcome: Equatable> {
    let outcome: Outcome
    let calls: [StorageCallLog.Entry]
    let before: EstateFiles
    let after: EstateFiles

    /// The non-writing half of the contract. Three things must hold: no
    /// forbidden call, no change to the estate file or its `-wal`, and the check
    /// registered the format table's declaration, which it does before every
    /// singleton query (an absent unregistered table stops there). The last one
    /// shows the recorder was actually in the path, so the first two cannot pass
    /// vacuously.
    func expectNonWriting() {
        let forbidden = calls.filter { !$0.permitted }.map(\.name)
        #expect(forbidden.isEmpty, "the format check made write, migrate or surface calls: \(forbidden)")
        #expect(before == after, "the format check changed the estate file or its -wal")
        #expect(calls.contains { $0.name == "openExisting(schema: GLKEstateFormat)" },
                "the check never registered the format declaration, so the recorder was not in the path")
    }
}

/// Runs `requireCurrent()` against `storage`, through the recorder, and reads
/// the estate file before and after. The caller has already made its fixture
/// writes, so the connection and WAL exist before the first snapshot.
func runCheck(_ storage: any Storage, at url: URL) async -> CheckRun<CurrentCheckOutcome> {
    let recorder = CallRecordingStorage(wrapping: storage)
    let before = EstateFiles(at: url)
    let outcome: CurrentCheckOutcome
    do {
        try await EstateFormatStore(storage: recorder).requireCurrent()
        outcome = .accepted
    } catch let error as EstateFormatError {
        outcome = .refused(error)
    } catch {
        outcome = .unexpected(String(describing: error))
    }
    let after = EstateFiles(at: url)
    return CheckRun(outcome: outcome, calls: recorder.log.entries, before: before, after: after)
}

/// Runs `readIfPresent()` against `storage`, through the recorder, and reads the
/// estate file before and after, as `runCheck` does.
func runRead(_ storage: any Storage, at url: URL) async -> CheckRun<ReadOutcome> {
    let recorder = CallRecordingStorage(wrapping: storage)
    let before = EstateFiles(at: url)
    let outcome: ReadOutcome
    do {
        outcome = .decoded(try await EstateFormatStore(storage: recorder).readIfPresent())
    } catch let error as EstateFormatError {
        outcome = .refused(error)
    } catch {
        outcome = .unexpected(String(describing: error))
    }
    let after = EstateFiles(at: url)
    return CheckRun(outcome: outcome, calls: recorder.log.entries, before: before, after: after)
}
