public enum MCPProtocolVersions {
    public static let supportedProtocolVersions: [String] = [
        "2025-11-25",
        "2025-03-26",
        "2024-11-05",
    ]

    public static var latestSupportedProtocolVersion: String {
        supportedProtocolVersions[0]
    }

    public static func negotiate(requested: String?) -> String {
        guard let requested, supportedProtocolVersions.contains(requested) else {
            return latestSupportedProtocolVersion
        }
        return requested
    }
}
