// Mootx01Environment.swift
//
// The environment `mootx01 serve` reads. A test binds `override` for its task tree so
// in-process serve runs see their own variables without `setenv`; a detached task or
// a thread does not inherit it. Unbound, it is the process environment. Other
// commands read the process environment directly.

import Foundation

enum Mootx01Environment {
    /// The environment for the current task tree; nil in production.
    @TaskLocal static var override: [String: String]?

    static var current: [String: String] {
        override ?? ProcessInfo.processInfo.environment
    }
}
