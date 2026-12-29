// Mootx01OutputTestSupport.swift
//
// Fakes for the `Mootx01Output` tests: a writer that records what each stream
// receives, and a rendezvous that holds the first of two tasks until the
// second arrives.

import Foundation
@testable import mootx01

/// Records the text a bound `Mootx01Output.Writer` receives, per stream.
final class OutputRecording: @unchecked Sendable {
    private let lock = NSLock()
    private var out: [String] = []
    private var err: [String] = []
    var stdout: [String] { lock.withLock { out } }
    var stderr: [String] { lock.withLock { err } }
    var writer: Mootx01Output.Writer {
        .init(standardOutput: { text in self.lock.withLock { self.out.append(text) } },
              standardError: { text in self.lock.withLock { self.err.append(text) } })
    }
}

/// Holds the first caller of `meet` until a second one arrives.
actor OutputRendezvous {
    private var first: CheckedContinuation<Void, Never>?
    func meet() async {
        if let first {
            first.resume()
        } else {
            await withCheckedContinuation { first = $0 }
        }
    }
}
