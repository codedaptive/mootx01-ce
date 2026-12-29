import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit
import ServingLib

extension AriaV2Dream {
    /// The v2 operation admits a caller-proposed clock instant and an
    /// association sweep mode.  The authority validates the proposed clock and
    /// may reject it; both fields are optional so existing callers that omit
    /// them continue to work without modification.
    public struct Request: Sendable, Equatable {
        public let estateID: UUID?
        /// A caller-proposed cycle clock: an instant in the ARIA accept set
        /// (`AriaV2Instant`); anything else throws -32602 immediately.  The authority enforces a
        /// 24-hour future ceiling before admitting the instant.
        public let now: Date?
        /// Association sweep mode: "all" = full-estate pass (10_000 probe
        /// ceiling), "off" = skip the sweep entirely, nil or absent = default
        /// cadence (50 probes, defaultProbeLimit).
        public let associates: String?
        /// The caller's argument object, for the reply's confirmation builder.
        let arguments: JSONValue

        public init(arguments: JSONValue) throws {
            self.arguments = arguments
            let decoder = try AriaV2ArgumentDecoder(
                arguments, allowedKeys: ["estate_id", "now", "associates"])
            estateID = try decoder.optionalUUID("estate_id")
            // `now` is a caller instant: the accept set (`AriaV2Instant`),
            // fractions allowed, offset applied.
            if let nowString = try decoder.optionalString("now") {
                guard let parsed = AriaV2Instant.date(nowString, fraction: true) else {
                    throw AriaV2InvalidArgument(
                        path: "now",
                        message: "Argument 'now' must be a valid ISO 8601 date-time string.",
                        correction: "Provide 'now' in the format YYYY-MM-DDTHH:MM:SSZ."
                    ).jsonRPCError
                }
                now = parsed
            } else {
                now = nil
            }
            // Normalise first, then validate. "OFF", "ALL", and "RECENT" are accepted
            // alongside their lowercase forms; any other value is refused with -32602
            // before the lower engine is reached, so no sweep runs on an unknown mode.
            if let rawAssociates = try decoder.optionalString("associates") {
                let normalised = rawAssociates.lowercased()
                guard normalised == "off" || normalised == "all" || normalised == "recent" else {
                    throw AriaV2InvalidArgument(
                        path: "associates",
                        message: "Argument 'associates' must be \"off\", \"all\", or \"recent\".",
                        allowed: ["off", "all", "recent"],
                        correction: "Use \"recent\" (default) for the 50-item cadence, \"all\" for a full-estate pass, or \"off\" to skip."
                    ).jsonRPCError
                }
                associates = normalised
            } else {
                associates = nil
            }
        }
    }
}
