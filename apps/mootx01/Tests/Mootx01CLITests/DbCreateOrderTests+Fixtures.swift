// DbCreateOrderTests+Fixtures.swift
//
// The fixed `now`, key recorder, stub errors and letter-case probe shared by the
// db create key-order suite's files.

#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// Records what the key provider and disposer were asked, under a lock. The
/// provider answers with a fixed key and the origin it was built with, or throws
/// the failure it was built with.
final class KeyRecorder: @unchecked Sendable {
    struct Provision: Sendable {
        let manifestExisted: Bool
        let directoryExisted: Bool
    }

    private let lock = NSLock()
    private var provisions: [Provision] = []
    private var disposals: [URL] = []
    private let failure: (any Error)?
    private let origin: EstateOpenPosture.KeyOrigin

    /// `origin` is the origin the provider reports with the key it returns. It
    /// defaults to `.minted`, the origin of a key this create made. `failure`, when
    /// set, is thrown instead, and then no origin is returned at all.
    init(failure: (any Error)? = nil, origin: EstateOpenPosture.KeyOrigin = .minted) {
        self.failure = failure
        self.origin = origin
    }

    var provisionCalls: [Provision] { lock.withLock { provisions } }
    var disposedURLs: [URL] { lock.withLock { disposals } }

    /// Answers `performCreate`'s one key request, with the key and its origin.
    func provide(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        // Read what is on disk at call time: the ordering is the thing under test.
        let entry = Provision(
            manifestExisted: FileManager.default.fileExists(atPath: record.manifestURL.path),
            directoryExisted: FileManager.default.fileExists(atPath: record.directory.path))
        lock.withLock { provisions.append(entry) }
        if let failure { throw failure }
        return (key: Data(repeating: 0x2A, count: 32), origin: origin)
    }

    func dispose(_ url: URL) -> [any Error] {
        lock.withLock { disposals.append(url) }
        return []
    }
}

enum StubKeyError: Error { case refused }

/// Seeds a regular probe in `directory`, the existing parent of an absent tail, and
/// reports whether the probe's ASCII case-swapped spelling resolves to the same entry
/// there. The registered lookup probes the parent directory itself (GeniusLocusKit
/// SPEC, Registered lookup), not the temporary root. The final probe link is not followed.
func probeParentFoldsLetterCase(_ directory: URL) throws -> Bool {
    let probe = directory.appendingPathComponent("CaseProbe")
    try Data("probe".utf8).write(to: probe)
    var original = stat()
    var spelled = stat()
    _ = lstat(probe.path, &original)
    let answered = lstat(directory.appendingPathComponent("cASEpROBE").path, &spelled) == 0
    return answered && spelled.st_dev == original.st_dev && spelled.st_ino == original.st_ino
}

extension DrainClosesEstateTests.DbCreateOrderTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    enum CleanupFailure: Error { case manifestFailure, removalFailure, disposalFailure }
}
#endif
