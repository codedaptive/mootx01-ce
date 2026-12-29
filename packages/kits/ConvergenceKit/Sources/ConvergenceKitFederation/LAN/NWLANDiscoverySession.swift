// NWLANDiscoverySession.swift — ConvergenceKitFederation
// The production LANDiscoverySession on Network.framework (NWListener + NWBrowser).

import Foundation
import MootProductIdentity
import Network
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.LANDiscovery"
)

// MARK: - NWLANDiscoverySession (Production)

/// Production LANDiscoverySession backed by Network.framework.
///
/// Uses NWListener to advertise this estate and NWBrowser to discover peers.
/// Both run on a serial dispatch queue to avoid concurrent NW state mutations.
public final class NWLANDiscoverySession: LANDiscoverySession, @unchecked Sendable {
    private var listener: NWListener?
    private var browser: NWBrowser?
    private let queue = DispatchQueue(label: MootProductIdentity.Queues.lanDiscovery, qos: .utility)

    public init() {}

    public func startAdvertising(txtRecord: [String: String], port: UInt16) throws {
        // Build NWTXTRecord using the subscript [String: String?] API.
        // encode() returns [String: String] — all four keys have valid string values.
        var nwTXT = NWTXTRecord()
        for (key, value) in txtRecord {
            nwTXT[key] = value
        }

        let params = NWParameters.tcp
        params.includePeerToPeer = true

        // Port 0 = OS-assigned. For a known relay port, use it explicitly.
        let nwPort: NWEndpoint.Port = port > 0 ? NWEndpoint.Port(rawValue: port)! : .any
        let l = try NWListener(using: params, on: nwPort)

        l.service = NWListener.Service(name: nil, type: LANFederationServiceType, txtRecord: nwTXT)
        l.serviceRegistrationUpdateHandler = { change in
            switch change {
            case .add(let endpoint):
                logger.debug("lan-discovery: advertiser registered endpoint \(String(describing: endpoint), privacy: .public)")
            case .remove(let endpoint):
                logger.debug("lan-discovery: advertiser removed endpoint \(String(describing: endpoint), privacy: .public)")
            @unknown default:
                break
            }
        }
        l.stateUpdateHandler = { state in
            logger.debug("lan-discovery: listener state \(String(describing: state), privacy: .public)")
        }
        l.newConnectionHandler = { connection in
            // Discovery only. Incoming TCP connections at this listener are
            // cancelled; relay connections are handled by LANRelay on its own port.
            connection.cancel()
        }
        l.start(queue: queue)
        listener = l
        logger.info("lan-discovery: NWListener started for \(LANFederationServiceType, privacy: .public)")
    }

    public func stopAdvertising() {
        listener?.cancel()
        listener = nil
        logger.info("lan-discovery: NWListener stopped")
    }

    public func startBrowsing(onPeerFound: @escaping @Sendable (String, LANFederationTXTRecord, String?) -> Void) {
        let descriptor = NWBrowser.Descriptor.bonjour(type: LANFederationServiceType, domain: "local.")
        let params = NWParameters()
        params.includePeerToPeer = true

        let b = NWBrowser(for: descriptor, using: params)
        b.browseResultsChangedHandler = { results, changes in
            for change in changes {
                switch change {
                case .added(let result):
                    if let txt = NWLANDiscoverySession.extractTXTRecord(from: result) {
                        let endpoint = NWLANDiscoverySession.endpointDescription(for: result)
                        onPeerFound(txt.fingerprint, txt, endpoint)
                    }
                case .changed(old: _, new: let result, flags: _):
                    // A changed result means the peer updated its TXT record.
                    // Re-deliver as an update so callers see the latest metadata.
                    if let txt = NWLANDiscoverySession.extractTXTRecord(from: result) {
                        let endpoint = NWLANDiscoverySession.endpointDescription(for: result)
                        onPeerFound(txt.fingerprint, txt, endpoint)
                    }
                case .removed:
                    // Peer removal is not surfaced via onPeerFound.
                    break
                case .identical:
                    break
                @unknown default:
                    break
                }
            }
        }
        b.stateUpdateHandler = { state in
            logger.debug("lan-discovery: browser state \(String(describing: state), privacy: .public)")
        }
        b.start(queue: queue)
        browser = b
        logger.info("lan-discovery: NWBrowser started for \(LANFederationServiceType, privacy: .public)")
    }

    public func stopBrowsing() {
        browser?.cancel()
        browser = nil
        logger.info("lan-discovery: NWBrowser stopped")
    }

    // MARK: Helpers

    /// Extract and decode the TXT record from an NWBrowser result.
    ///
    /// Returns nil if the result has no metadata, if the metadata is not a TXT
    /// record, or if the decoded record is missing the mandatory "fp" field.
    ///
    /// NWTXTRecord is a Sequence of (String, NWTXTRecord.Entry) tuples.
    /// We iterate keys and use the String subscript r[key] -> String? to extract
    /// values — the Entry type is opaque but the subscript returns String?.
    private static func extractTXTRecord(from result: NWBrowser.Result) -> LANFederationTXTRecord? {
        guard case .bonjour(let txt) = result.metadata else { return nil }
        var dict: [String: String] = [:]
        for (key, _) in txt {
            if let v = txt[key] {
                dict[key] = v
            }
        }
        return LANFederationTXTRecord.decode(dict)
    }

    /// Human-readable description of the endpoint for a browser result.
    private static func endpointDescription(for result: NWBrowser.Result) -> String? {
        switch result.endpoint {
        case .service(let name, let type_, let domain, _):
            return "\(name).\(type_)\(domain)"
        case .hostPort(let host, let port):
            return "\(host):\(port)"
        default:
            return nil
        }
    }
}
