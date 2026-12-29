/// Untrusted wire identifiers presented for closed-suite resolution.
///
/// Text identifiers remain UTF-8 bytes so matching cannot trim, case-fold,
/// normalize, coerce, or otherwise transform attacker-controlled input.
public struct SecretSyncAlgorithmSuiteIdentifiers: Sendable, Equatable {
    public let suiteID: UInt16
    public let suiteNameUTF8: [UInt8]
    public let version: UInt16
    public let digestUTF8: [UInt8]
    public let signatureUTF8: [UInt8]
    public let publicKeyEncodingUTF8: [UInt8]
    public let keyEnvelopeUTF8: [UInt8]
    public let payloadUTF8: [UInt8]

    /// Creates an untrusted complete tuple for exact registry resolution.
    public init(
        suiteID: UInt16,
        suiteNameUTF8: [UInt8],
        version: UInt16,
        digestUTF8: [UInt8],
        signatureUTF8: [UInt8],
        publicKeyEncodingUTF8: [UInt8],
        keyEnvelopeUTF8: [UInt8],
        payloadUTF8: [UInt8]
    ) {
        self.suiteID = suiteID
        self.suiteNameUTF8 = suiteNameUTF8
        self.version = version
        self.digestUTF8 = digestUTF8
        self.signatureUTF8 = signatureUTF8
        self.publicKeyEncodingUTF8 = publicKeyEncodingUTF8
        self.keyEnvelopeUTF8 = keyEnvelopeUTF8
        self.payloadUTF8 = payloadUTF8
    }
}
