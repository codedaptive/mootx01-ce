// ControlChannel+TestHooks.swift
//
// Installing the test seams' hooks.

import Dispatch
import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ControlChannel {
    /// Install or clear the test seam described at `serveCompletionHook`.
    /// Production never calls this, so `serve` runs no hook beyond the nil check.
    ///
    /// - Parameter hook: The observer to run after each connection closes, or nil to clear it.
    func setServeCompletionHook(_ hook: (@Sendable () -> Void)?) {
        serveCompletionHook = hook
    }

    /// Install or clear the test seam described at `acceptedConnectionHook`.
    /// Production never calls this, so the accept thread runs only a nil check per connection.
    /// Call it before `start()`: the accept thread takes its copy of the hook when it starts.
    ///
    /// - Parameter hook: The observer to run on each accepted descriptor, or nil to clear it.
    func setAcceptedConnectionHook(_ hook: (@Sendable (@escaping @Sendable () -> Bool) -> Void)?) {
        acceptedConnectionHook = hook
    }
}
