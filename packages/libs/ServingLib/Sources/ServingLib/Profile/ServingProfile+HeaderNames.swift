extension ServingProfile {

    public var sequenceHeader: String { Self.asciiLowercased(sequenceHeaderWireName) }

    public var requestMACHeader: String { Self.asciiLowercased(requestMACHeaderWireName) }

    public var responseMACHeader: String { Self.asciiLowercased(responseMACHeaderWireName) }

    private static func asciiLowercased(_ name: String) -> String {
        String(decoding: name.utf8.map { (0x41...0x5A).contains($0) ? $0 + 0x20 : $0 }, as: UTF8.self)
    }
}
