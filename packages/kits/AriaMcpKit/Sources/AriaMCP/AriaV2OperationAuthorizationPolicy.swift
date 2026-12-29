// AriaV2OperationAuthorizationPolicy.swift — the internal admission policy.

import AriaMCPWire

/// Internal admission and authorization policy. Public metadata remains the
/// contract's two-value read/write vocabulary.
enum AriaV2OperationAuthorizationPolicy: Sendable, Equatable {
    case inspection
    case mutation
}
