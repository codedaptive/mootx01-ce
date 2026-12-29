import Foundation

extension FirstPartyAuthProtocol {

    public static let nonceByteCount = 32

    public static let sessionIdentifierByteCount = 16

    public static let macByteCount = 32

    public static let maxChallenges = 128

    public static let challengeLifetime: UInt64 = 30

    public static let maxSessions = 64

    public static let sessionIdleTimeout: UInt64 = 900

    public static let sessionAbsoluteTimeout: UInt64 = 28_800

    public static let replayWindowWidth: UInt64 = 128

    public static let handshakeMaxBodyBytes = 8 * 1024
}
