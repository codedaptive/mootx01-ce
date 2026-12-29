import SubstrateTypes

public struct FingerprintWire: Sendable, Codable, Hashable {
    public let block0: UInt64
    public let block1: UInt64
    public let block2: UInt64
    public let block3: UInt64

    public init(_ fp: Fingerprint256) {
        self.block0 = fp.block0
        self.block1 = fp.block1
        self.block2 = fp.block2
        self.block3 = fp.block3
    }

    public var asFingerprint: Fingerprint256 {
        Fingerprint256(block0: block0, block1: block1, block2: block2, block3: block3)
    }
}
