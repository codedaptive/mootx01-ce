extension MootProductIdentity {

    public static func hasUnicodeScalarPrefix(_ text: String, _ prefix: String) -> Bool {
        text.unicodeScalars.starts(with: prefix.unicodeScalars)
    }
}
