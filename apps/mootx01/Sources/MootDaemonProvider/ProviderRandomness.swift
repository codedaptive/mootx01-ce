/// Cryptographic randomness, injected.
public typealias ProviderRandomness = @Sendable (_ byteCount: Int) -> [UInt8]
