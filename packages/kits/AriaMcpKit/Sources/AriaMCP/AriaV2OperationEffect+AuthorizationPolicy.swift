// AriaV2OperationEffect+AuthorizationPolicy.swift — an effect's authorization policy.

import AriaMCPWire

extension AriaV2OperationEffect {
    var authorizationPolicy: AriaV2OperationAuthorizationPolicy {
        switch self {
        case .read:
            return .inspection
        case .write:
            return .mutation
        }
    }
}
