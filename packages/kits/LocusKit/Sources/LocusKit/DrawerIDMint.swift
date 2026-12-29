// DrawerIDMint.swift — where a captured drawer's id comes from.
//
// Drawer rows filed by `capture`, `captureBatch` and `captureDatasetHandle`
// take their id from `mintDrawerID()`: a fresh UUID in Swift's uppercase
// spelling. `seedWing` does not use it: it pins the charter id for a
// default-roster wing and uses its own UUID for any other wing.
//
// In a debug (test) build a test can run a block under a sequence instead
// (`withSequentialDrawerIDs`): the captures made inside it, by its own task
// and the calls it awaits, take ids `00000000-0000-4000-8000-<12 hex
// digits>` counting up from 1 in mint order, so a fixture built twice
// carries ids in capture order and a recorded recall output whose ties fall
// to the id comparison is reproducible. The sequence is a task-local value,
// so tests running in parallel never share it. Compiled out of a release
// build.

import Foundation

public enum DrawerIDMint {
    #if DEBUG
    /// The counter one `withSequentialDrawerIDs` block draws from.
    public final class Sequence: @unchecked Sendable {
        private let lock = NSLock()
        private var next: UInt64 = 1
        func take() -> UInt64 {
            lock.lock()
            defer { lock.unlock() }
            let value = next
            next += 1
            return value
        }
    }
    @TaskLocal static var sequence: Sequence?
    #endif

    /// The id of the next drawer row the estate mints.
    static func mintDrawerID() -> String {
        #if DEBUG
        if let sequence {
            return String(format: "00000000-0000-4000-8000-%012llX", sequence.take())
        }
        #endif
        return UUID().uuidString
    }

    #if DEBUG
    /// TEST-ONLY: run `body` with this task's captures minting sequential
    /// drawer ids from 1.
    public static func withSequentialDrawerIDs<T>(_ body: () async throws -> T) async rethrows -> T {
        try await $sequence.withValue(Sequence()) { try await body() }
    }
    #endif
}
