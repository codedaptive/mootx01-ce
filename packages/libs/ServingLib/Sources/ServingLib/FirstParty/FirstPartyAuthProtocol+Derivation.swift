import SubstrateKernel

extension FirstPartyAuthProtocol {

    public static func descriptorKey(installationRoot: [UInt8], profile: ServingProfile) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: [UInt8](repeating: 0, count: 32),
            info: Array(profile.descriptorDomain.utf8),
            outputByteCount: macByteCount
        )
    }

    public static func authKey(
        installationRoot: [UInt8], descriptorDigest: [UInt8], profile: ServingProfile
    ) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: descriptorDigest,
            info: Array(profile.authDomain.utf8),
            outputByteCount: macByteCount
        )
    }

    public static func sessionKey(
        installationRoot: [UInt8], transcript: [UInt8], profile: ServingProfile
    ) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: SHA256.hash(transcript),
            info: Array(profile.sessionKeyDomain.utf8),
            outputByteCount: macByteCount
        )
    }
}
