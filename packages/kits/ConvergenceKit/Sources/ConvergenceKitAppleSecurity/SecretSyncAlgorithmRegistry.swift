/// Closed registry for the ratified SecretSync v1 algorithm suite.
///
/// The registry performs identification only. It does not hash, sign,
/// encrypt, decrypt, wrap keys, access custody, or choose a provider.
public enum SecretSyncAlgorithmRegistry {
    public static let suiteID: UInt16 = 0x0001
    public static let suiteName =
        "mootx01.secret-sync.hpke-p256-aesgcm-sha256.v1"
    public static let version: UInt16 = 1
    public static let digestAlgorithm = "sha256"
    public static let signatureAlgorithm = "ecdsa-p256-sha256-raw64"
    public static let publicKeyEncoding = "p256-x963-uncompressed"
    public static let keyEnvelopeAlgorithm =
        "hpke-p256-hkdf-sha256-aesgcm256-base"
    public static let payloadAlgorithm = "aes-gcm-256-nonce12-tag16"

    private static let suite = SecretSyncAlgorithmSuite(
        suiteID: suiteID,
        suiteName: suiteName,
        version: version,
        digestAlgorithm: digestAlgorithm,
        signatureAlgorithm: signatureAlgorithm,
        publicKeyEncoding: publicKeyEncoding,
        keyEnvelopeAlgorithm: keyEnvelopeAlgorithm,
        payloadAlgorithm: payloadAlgorithm
    )

    private static let suiteNameUTF8 = Array(suiteName.utf8)
    private static let digestUTF8 = Array(digestAlgorithm.utf8)
    private static let signatureUTF8 = Array(signatureAlgorithm.utf8)
    private static let publicKeyEncodingUTF8 =
        Array(publicKeyEncoding.utf8)
    private static let keyEnvelopeUTF8 =
        Array(keyEnvelopeAlgorithm.utf8)
    private static let payloadUTF8 = Array(payloadAlgorithm.utf8)

    /// Resolves the complete exact tuple when the local suite is available.
    ///
    /// Every numeric and byte identifier must match in one atomic check.
    /// Unknown, malformed, mixed, or unavailable input fails closed.
    public static func resolve(
        _ identifiers: SecretSyncAlgorithmSuiteIdentifiers,
        availability: SecretSyncAlgorithmAvailability
    ) throws -> SecretSyncAlgorithmSuite {
        guard
            identifiers.suiteID == suiteID,
            identifiers.suiteNameUTF8 == suiteNameUTF8,
            identifiers.version == version,
            identifiers.digestUTF8 == digestUTF8,
            identifiers.signatureUTF8 == signatureUTF8,
            identifiers.publicKeyEncodingUTF8 == publicKeyEncodingUTF8,
            identifiers.keyEnvelopeUTF8 == keyEnvelopeUTF8,
            identifiers.payloadUTF8 == payloadUTF8
        else {
            throw SecretSyncAppleSecurityError.unsupportedSuite
        }
        guard availability == .available else {
            throw SecretSyncAppleSecurityError.suiteUnavailable
        }
        return suite
    }
}
