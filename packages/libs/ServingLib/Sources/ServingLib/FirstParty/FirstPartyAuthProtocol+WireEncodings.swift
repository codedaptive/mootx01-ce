import Foundation

extension FirstPartyAuthProtocol {

    public static func base64URLEncode(_ bytes: [UInt8]) -> String {
        Data(bytes).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }

    public static func base64URLDecode(_ string: String) -> [UInt8]? {
        guard !string.isEmpty else { return nil }
        for character in string.unicodeScalars {
            let isAlphabet = (character >= "A" && character <= "Z")
                || (character >= "a" && character <= "z")
                || (character >= "0" && character <= "9")
                || character == "-" || character == "_"
            guard isAlphabet else { return nil }
        }
        let remainder = string.count % 4
        guard remainder != 1 else { return nil }
        var standard = string
            .replacingOccurrences(of: "-", with: "+")
            .replacingOccurrences(of: "_", with: "/")
        if remainder != 0 {
            standard += String(repeating: "=", count: 4 - remainder)
        }
        guard let data = Data(base64Encoded: standard) else { return nil }
        let decoded = Array(data)
        guard base64URLEncode(decoded) == string else { return nil }
        return decoded
    }

    public static func parseSequenceHeader(_ raw: String) -> UInt64? {
        guard !raw.isEmpty else { return nil }
        guard raw.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
        guard raw.first != "0" else { return nil }
        return UInt64(raw)
    }

    public static func formatSequenceHeader(_ sequence: UInt64) -> String {
        String(sequence)
    }
}
