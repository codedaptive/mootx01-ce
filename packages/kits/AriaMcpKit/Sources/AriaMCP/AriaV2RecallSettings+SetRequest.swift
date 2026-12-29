// The recall setting set request.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

extension AriaV2RecallSettings {
    /// A set call: `{<key>: value}`, the value required and validated against
    /// the setting's values.
    public struct SetRequest: Sendable, Equatable {
        public let setting: Setting
        public let value: String

        public init(setting: Setting, arguments: JSONValue) throws {
            let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [setting.key])
            let value = try decoder.requireString(setting.key)
            if !setting.allowed.contains(value) {
                throw AriaV2InvalidArgument(
                    path: setting.key,
                    message: "\(setting.key) must be one of \(setting.allowed.joined(separator: ", "))",
                    allowed: setting.allowed,
                    correction: "Pass one of the allowed values; \(setting.statusToolName) shows the current value."
                ).jsonRPCError
            }
            self.setting = setting
            self.value = value
        }
    }
}
