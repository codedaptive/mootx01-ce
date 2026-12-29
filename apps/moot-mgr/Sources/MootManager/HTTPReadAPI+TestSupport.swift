// HTTPReadAPI+TestSupport.swift
//
// The concurrency gate, exposed for tests.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Test support

    /// The concurrency gate for this server. Exposed so tests can inspect
    /// gate depth without going through the full resident-host harness.
    var testConnGate: MootMgrConnGate { connGate }
}
