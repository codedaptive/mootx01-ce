extension AriaResident {
    /// Treats a missing or empty MOOTX01_HTTP_PORT as unset. Otherwise accepts
    /// only ASCII digits representing a port in 0–65535, including leading zeros.
    public static func parseHTTPPort(banner: String, raw: String?) -> HTTPPortSetting {
        guard let raw, !raw.isEmpty else { return .unset }
        guard raw.utf8.allSatisfy({ (UInt8(ascii: "0")...UInt8(ascii: "9")).contains($0) }),
              let port = UInt16(raw) else {
            return .refused(HTTPPortRefusal(banner: banner, value: raw))
        }
        return .port(port)
    }
}
