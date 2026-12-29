extension GrantHKDF {
    public static func deriveKey(
        inputKeyMaterial: [UInt8],
        salt: [UInt8],
        info: [UInt8],
        outputByteCount: Int
    ) -> [UInt8] {
        var prk = extract(salt: salt, ikm: inputKeyMaterial)
        let okm = expand(prk: prk, info: info, length: outputByteCount)
        secureZero(&prk)
        return okm
    }
}
