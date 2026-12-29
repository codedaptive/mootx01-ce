// LANFederationTXTRecord.swift — ConvergenceKitFederation
//
// The four-field TXT record of an mDNS advertisement, with its wire encode/decode.

import Foundation

// MARK: - TXT Record

/// The four-field TXT record carried in each mDNS advertisement.
///
/// INVARIANT: these are the ONLY fields that may appear in the TXT record.
/// Adding a fifth field requires a protocol version bump and a corresponding
/// update to the NEGATIVE test in LANDiscoveryTXTNegativeTests that asserts exactly
/// {fp, n, v, p} are present and nothing else.
public struct LANFederationTXTRecord: Sendable, Equatable {
    /// Short fingerprint: SHA-256(publicKey).prefix(8).hex — 16 lowercase hex chars.
    public let fingerprint: String

    /// User-chosen display name, truncated to 63 bytes UTF-8 to fit TXT record limits.
    /// Mootx01 display names are already short; the truncation is a defensive cap.
    public let displayName: String

    /// Protocol version. "1" for the discovery wire format.
    public let protocolVersion: String

    /// The relay port this estate is listening on for LANRelay connections.
    /// Carried in discovery so the connecting side can open a TCP socket without
    /// a second round-trip. Zero means "not yet advertising a relay port."
    public let relayPort: UInt16

    public init(fingerprint: String, displayName: String, protocolVersion: String = "1", relayPort: UInt16) {
        self.fingerprint = fingerprint
        // 63-byte cap: defensive truncation. See TXT RECORD INVARIANT comment in LANDiscovery.swift.
        let nameBytes = displayName.utf8.prefix(63)
        self.displayName = String(bytes: nameBytes, encoding: .utf8) ?? displayName
        self.protocolVersion = protocolVersion
        self.relayPort = relayPort
    }

    // MARK: TXT wire encoding / decoding

    /// Encode to `[String: String]` for NWTXTRecord.
    ///
    /// FOUR KEYS ONLY: "fp", "n", "v", "p". This is the single write path for
    /// the TXT wire format. The NEGATIVE invariant test in LANDiscoveryTXTNegativeTests
    /// verifies that no additional keys appear after encoding.
    ///
    /// NWTXTRecord uses String-valued entries (subscript: [String: String?]).
    func encode() -> [String: String] {
        [
            "fp": fingerprint,
            "n":  displayName,
            "v":  protocolVersion,
            "p":  String(relayPort),
        ]
    }

    /// Decode from `[String: String]` (NWTXTRecord string values).
    ///
    /// Returns `nil` if the mandatory "fp" field is absent. "n" defaults to
    /// empty string, "v" defaults to "1", "p" defaults to 0 — graceful
    /// degradation for future protocol extensions.
    static func decode(_ dict: [String: String]) -> LANFederationTXTRecord? {
        guard let fp = dict["fp"] else {
            return nil  // fingerprint is mandatory — reject without it
        }
        let name = dict["n"] ?? ""
        let version = dict["v"] ?? "1"
        let port = dict["p"].flatMap(UInt16.init) ?? 0
        return LANFederationTXTRecord(
            fingerprint: fp,
            displayName: name,
            protocolVersion: version,
            relayPort: port
        )
    }
}
