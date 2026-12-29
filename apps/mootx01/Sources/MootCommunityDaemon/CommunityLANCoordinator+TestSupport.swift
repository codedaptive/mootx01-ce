// CommunityLANCoordinator+TestSupport.swift
// Test-support accessors of the LAN coordinator.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension CommunityLANCoordinator {
    // MARK: - Test-support accessors

    /// Installs the test-only accept announcement captured by the next start().
    /// Production leaves this nil, and the accept thread makes no announcement.
    func _setTestAcceptingSignal(_ signal: (@Sendable () -> Void)?) {
        _testAcceptingSignal = signal
    }

    /// Returns the active bearer token, or nil if the coordinator is not serving.
    ///
    /// This is a test-only accessor: it lets tests authenticate HTTP requests
    /// without needing to parse the wire format. Never expose this in production
    /// surfaces — the token is a private credential.
    public func testToken() -> String? {
        if case let .active(_, credential, _, _, _, _) = servingState {
            return credential.token
        }
        return nil
    }

    /// Override the token validity window. Used in tests to exercise expiry
    /// without requiring real clock advances.
    public func setTokenValidity(seconds: TimeInterval) {
        tokenValiditySeconds = seconds
    }

    /// Set policyForbidsRefresh to true. Used in tests to exercise the
    /// lan-policy-forbidden refusal path.
    public func enablePolicyForbidsRefresh() {
        policyForbidsRefresh = true
    }
}
