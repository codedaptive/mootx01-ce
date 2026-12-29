// ControlChannel+CapturedAcceptThread.swift
//
// The lifecycle tests' view of the channel's accept thread.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ControlChannel {
    /// Capture the private thread while isolated to its owning actor. Reflection
    /// keeps this observation test-only; a renamed property fails the caller's
    /// #require instead of silently dropping the completion assertion.
    func capturedAcceptThreadForTest() -> AcceptThreadObservation? {
        guard let thread = Mirror(reflecting: self).children.first(where: {
            $0.label == "acceptThread"
        })?.value as? Thread else { return nil }
        return AcceptThreadObservation(thread: thread)
    }
}
