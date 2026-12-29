// mootx01-daemon-contract-host/ContractHostRoot.swift
//
// The gate on the first-party root this host serves under. The root comes from
// MOOT_CONTRACT_TEST_AUTH_ROOT_HEX, so whoever sets the environment holds the
// key to the first-party lane. This binary is a declared product, and
// `swift build -c release` of the package builds it, so the gate lives in the
// binary itself: a release build runs, refuses without evaluating the
// environment, and exits 1; only a debug build (what ContractDaemonHarness
// spawns during tests) takes the root.

enum ContractHostRoot {
    #if DEBUG
    static let buildAcceptsEnvironmentRoot = true
    #else
    static let buildAcceptsEnvironmentRoot = false
    #endif

    enum Refusal: Error, Equatable {
        case releaseBuild
        case missing
        case malformed
    }

    /// The 32-byte root from MOOT_CONTRACT_TEST_AUTH_ROOT_HEX, or why there is none.
    /// When `buildAcceptsEnvironmentRoot` is false `environment` is not evaluated.
    static func resolve(
        environment: @autoclosure () -> [String: String],
        buildAcceptsEnvironmentRoot: Bool
    ) -> Result<[UInt8], Refusal> {
        guard buildAcceptsEnvironmentRoot else { return .failure(.releaseBuild) }
        guard let rootHex = environment()["MOOT_CONTRACT_TEST_AUTH_ROOT_HEX"] else { return .failure(.missing) }
        guard let root = hexToBytes(rootHex), root.count == 32 else { return .failure(.malformed) }
        return .success(root)
    }
}

/// Decode a hex string into a byte array.
/// Returns nil for odd-length strings or non-hex characters.
private func hexToBytes(_ hex: String) -> [UInt8]? {
    guard hex.count % 2 == 0 else { return nil }
    var bytes = [UInt8]()
    bytes.reserveCapacity(hex.count / 2)
    var index = hex.startIndex
    while index < hex.endIndex {
        let next = hex.index(index, offsetBy: 2)
        guard let byte = UInt8(hex[index..<next], radix: 16) else { return nil }
        bytes.append(byte)
        index = next
    }
    return bytes
}
