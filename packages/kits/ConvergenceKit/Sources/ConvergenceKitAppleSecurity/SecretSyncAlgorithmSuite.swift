/// The single immutable algorithm suite accepted by `SecretSyncAlgorithmRegistry`.
///
/// The initializer is module-internal so callers cannot manufacture a
/// registry-approved suite from arbitrary identifiers.
public struct SecretSyncAlgorithmSuite: Sendable, Equatable {
    public let suiteID: UInt16
    public let suiteName: String
    public let version: UInt16
    public let digestAlgorithm: String
    public let signatureAlgorithm: String
    public let publicKeyEncoding: String
    public let keyEnvelopeAlgorithm: String
    public let payloadAlgorithm: String

    init(
        suiteID: UInt16,
        suiteName: String,
        version: UInt16,
        digestAlgorithm: String,
        signatureAlgorithm: String,
        publicKeyEncoding: String,
        keyEnvelopeAlgorithm: String,
        payloadAlgorithm: String
    ) {
        self.suiteID = suiteID
        self.suiteName = suiteName
        self.version = version
        self.digestAlgorithm = digestAlgorithm
        self.signatureAlgorithm = signatureAlgorithm
        self.publicKeyEncoding = publicKeyEncoding
        self.keyEnvelopeAlgorithm = keyEnvelopeAlgorithm
        self.payloadAlgorithm = payloadAlgorithm
    }
}
