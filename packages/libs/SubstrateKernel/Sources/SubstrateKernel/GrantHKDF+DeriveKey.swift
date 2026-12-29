// GrantHKDF+DeriveKey.swift: the public HKDF-SHA256 key derivation.

extension GrantHKDF {
    public static func deriveKey(
        inputKeyMaterial: [UInt8],
        salt: String,
        info: [UInt8],
        outputByteCount: Int
    ) -> [UInt8] {
        deriveKey(
            inputKeyMaterial: inputKeyMaterial,
            salt: Array(salt.utf8),
            info: info,
            outputByteCount: outputByteCount
        )
    }
}
