// Mootx01Output.swift
//
// Where the CLI's output goes. Every text write the mootx01 module makes to
// stdout or stderr goes through here; the one exception is `mootx01 proxy`'s
// forwarded JSON-RPC frames, raw bytes written to stdout as they arrive.
// Unbound (production), each call site makes its own write to the process's
// stdout or stderr. A test binds a `Writer` for its task tree and receives the
// text instead, so in-process CLI runs can capture their output side by side.
// A detached task or a thread does not inherit it. Lines other modules write
// go to the process's descriptors either way.

import Foundation

enum Mootx01Output {
    /// Receives the text a bound task tree writes, exactly as it would reach
    /// the stream.
    struct Writer: Sendable {
        let standardOutput: @Sendable (String) -> Void
        let standardError: @Sendable (String) -> Void

        init(standardOutput: @escaping @Sendable (String) -> Void,
             standardError: @escaping @Sendable (String) -> Void) {
            self.standardOutput = standardOutput
            self.standardError = standardError
        }
    }

    /// The writer for the current task tree; nil in production.
    @TaskLocal static var writer: Writer?

    /// Hands `text` to the bound writer and answers true, or, unbound, runs
    /// `unbound` (the call site's own stdout write) and answers its result.
    @discardableResult
    static func standardOutput(_ text: String, unbound: () -> Bool) -> Bool {
        guard let writer else { return unbound() }
        writer.standardOutput(text)
        return true
    }

    /// Hands `text` to the bound writer and answers true, or, unbound, runs
    /// `unbound` (the call site's own stderr write) and answers its result.
    @discardableResult
    static func standardError(_ text: String, unbound: () -> Bool) -> Bool {
        guard let writer else { return unbound() }
        writer.standardError(text)
        return true
    }
}
