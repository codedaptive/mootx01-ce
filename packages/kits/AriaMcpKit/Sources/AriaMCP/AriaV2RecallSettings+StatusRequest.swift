// The recall setting status request.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

extension AriaV2RecallSettings {
    /// A status call: `{}` only. Any key is an invalid argument, worded as
    /// `moot_monitoring_status` words it.
    public struct StatusRequest: Sendable, Equatable {
        public let setting: Setting

        public init(setting: Setting, arguments: [String: JSONValue]) throws {
            if let argument = arguments.keys.sorted().first {
                let tool = setting.statusToolName
                let message = "\(tool) is inspection-only in ARIA v2 and accepts no arguments"
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: message,
                    data: .object([
                        "code": .string("invalid_argument"),
                        "path": .string(AriaV2InvalidArgument.jsonPathMember(argument)),
                        "message": .string(message),
                        "correction": .string("Call \(tool) with an empty arguments object."),
                    ])
                )
            }
            self.setting = setting
        }
    }
}
