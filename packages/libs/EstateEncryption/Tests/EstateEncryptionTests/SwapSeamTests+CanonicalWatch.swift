// SwapSeamTests+CanonicalWatch.swift
//
// The swap seam's step-3 rename: at the moment the encrypted copy is renamed onto the canonical
// path, that path still holds the original's bytes, and the swap then lands. The canonical
// watch observes each rename onto the canonical path. The suite is described in
// SwapSeamTests.swift.
//
// Default lane: unfenced. The test works in a fresh temporary directory and removes it on exit,
// pass or fail.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Records, at each rename onto the canonical path, whether that path held the
/// original's bytes at that moment. The seam closures are `@Sendable`, so the record
/// guards its value with a lock.
private final class SeamCanonicalRecord: @unchecked Sendable {
    private let lock = NSLock()
    private var held: Bool?

    /// The answer recorded by the most recent rename onto the canonical path, or nil when none ran.
    var lastHeld: Bool? {
        lock.withLock { held }
    }

    /// Stores the answer for the rename now running.
    func record(_ value: Bool) {
        lock.withLock { held = value }
    }
}

/// `.system` with a watch. Before a rename onto `canonical`, the record notes whether
/// `canonical` holds `originalBytes` at that moment, then the rename goes through.
/// Every other call goes through `.system` unchanged.
private func seamCanonicalWatch(
    canonical: String,
    originalBytes: Data,
    record: SeamCanonicalRecord
) -> Migrator.SwapOps {
    let system = Migrator.SwapOps.system
    return Migrator.SwapOps(
        rename: { from, to in
            if to == canonical {
                let bytes = try? Data(contentsOf: URL(fileURLWithPath: canonical))
                record.record(bytes == originalBytes)
            }
            return system.rename(from, to)
        },
        link: system.link,
        unlink: system.unlink)
}

extension SwapSeamTests {
    /// At the moment the encrypted copy is renamed onto the canonical path, that path
    /// still holds the original's bytes. The swap then lands, and the aside link keeps
    /// the original.
    @Test("The canonical path holds the original when the step-3 rename runs, and the swap lands")
    func canonicalPathHoldsTheOriginalWhenTheStep3RenameRuns() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swap-seam")
        defer { try? FileManager.default.removeItem(at: dir) }
        let e = try SeamEstate(in: dir)
        let record = SeamCanonicalRecord()
        let ops = seamCanonicalWatch(
            canonical: e.original.path,
            originalBytes: seamOriginalBytes,
            record: record)

        let result = try Migrator.swapIntoPlace(
            original: e.original, encryptedCopy: e.copy, ops: ops)

        #expect(
            record.lastHeld == true,
            "the canonical path held the original's bytes when the step-3 rename ran")
        #expect(result.aside.path == e.aside.path)
        #expect(result.movedSiblings.count == 2, "both siblings were set aside")
        #expect(seamBytes(e.original) == seamCopyBytes, "the canonical path holds the copy")
        #expect(seamBytes(e.aside) == seamOriginalBytes, "the aside link holds the original")
    }
}
