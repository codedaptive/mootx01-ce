// AllocProbe+Measure.swift: run a body under the probe and report its reading.

import Foundation

#if canImport(Darwin)
import Darwin

extension AllocProbe {
    /// Run `body` and report the heap blocks it allocated. `thisThreadOnly`
    /// restricts the count to the calling thread (for code that does not leave
    /// it); `body` must not suspend when it is set, or the count would be of a
    /// different thread's work.
    static func measure<T>(
        thisThreadOnly: Bool, _ body: () throws -> T
    ) rethrows -> (value: T, reading: AllocReading) {
        begin(thisThreadOnly: thisThreadOnly, thisTaskOnly: false)
        do {
            let value = try body()
            return (value, end())
        } catch {
            _ = end()
            throw error
        }
    }

    /// Run an async `body` and report the heap blocks allocated while the
    /// calling task ran it, on any thread (see the scopes above). The caller
    /// must be on a task.
    static func measureAsync<T>(
        _ body: () async throws -> T
    ) async rethrows -> (value: T, reading: AllocReading) {
        begin(thisThreadOnly: false, thisTaskOnly: true)
        do {
            let value = try await body()
            return (value, end())
        } catch {
            _ = end()
            throw error
        }
    }

    /// The lowest reading over `runs` repetitions of the async `body`. A
    /// task's own allocations vary a little from run to run (a cache that
    /// warms, a dictionary that resizes at a different moment), so the
    /// minimum is the steady-state figure.
    static func minimumReadingAsync(
        runs: Int, _ body: () async throws -> Void
    ) async rethrows -> AllocReading {
        var best: AllocReading?
        for _ in 0..<max(runs, 1) {
            let (_, reading) = try await measureAsync { try await body() }
            if let current = best {
                best = AllocReading(
                    allocations: min(current.allocations, reading.allocations),
                    peakLiveBytes: min(current.peakLiveBytes, reading.peakLiveBytes))
            } else {
                best = reading
            }
        }
        return best!
    }
}

#endif
