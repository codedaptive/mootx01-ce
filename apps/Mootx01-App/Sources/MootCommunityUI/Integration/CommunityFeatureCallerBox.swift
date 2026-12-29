import Foundation
import MootCommunityGateway
import ServingLib

/// Shared authenticated caller attachment for the Community feature ports.
///
/// The caller exists only while the resident daemon has passed readiness and
/// authentication. Disconnecting clears it atomically, so no feature can keep
/// using a caller from an earlier daemon instance.
public actor CommunityFeatureCallerBox {
    private var caller: (any MootEstateCalling)?

    public init() {}

    public func attach(_ caller: (any MootEstateCalling)?) {
        self.caller = caller
    }

    func call(_ method: String, arguments: [String: JSONValue] = [:]) async -> JSONValue? {
        guard let caller else { return nil }
        let result = await caller.callToolFull(method, arguments: arguments)
        if result.failureDisposition == .ambiguous {
            return result.structured
        }
        guard !result.isError else { return nil }
        return result.structured
    }
}
