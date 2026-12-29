extension AriaResident {
    /// The caller's banner and the rejected HTTP port setting.
    public struct HTTPPortRefusal: Equatable, Sendable {
        public let banner: String
        public let value: String

        /// Preserves the supplied value verbatim for diagnostics.
        public init(banner: String, value: String) {
            self.banner = banner
            self.value = value
        }

        /// The fatal startup diagnostic.
        public var message: String {
            "\(banner) fatal: MOOTX01_HTTP_PORT='\(value)' is not a valid TCP port (0–65535)."
        }
    }
}
