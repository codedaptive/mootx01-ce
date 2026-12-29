// macOS-only, as DaemonReadiness is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

extension DaemonReadiness {

    // MARK: Handshake

    /// Narrow this authenticated session before initialization or any stable
    /// provider call. The daemon records the restriction against the verified
    /// session; it cannot be widened by later tool arguments.
    static func restrictRecallToExportable(_ caller: MootCaller) async -> Bool {
        guard let response = try? await caller.exchange(
            method: ServingProfile.mootx01.restrictRecallToExportableMethod,
            params: nil
        ), case .result(let value) = response.payload,
        value.objectValue == ["restricted": .bool(true)] else {
            return false
        }
        return true
    }

    /// Gate 3: run MCP `initialize` and require the daemon's own answer to match
    /// the descriptor it published, then gate 4's lifecycle notification.
    ///
    /// Five fields must agree:
    ///   - `protocolVersion`: the version the daemon actually negotiates.
    ///   - `serverInfo.name`: the contracted dispatcher identity.
    ///   - `serverInfo.version`: the descriptor's `binaryVersion` — catches a
    ///     stale descriptor left behind by an upgrade.
    ///   - `serverInfo.instanceIdentifier`: the process answering is the daemon
    ///     instance the descriptor named.
    ///   - `serverInfo.estateIdentifier`: that instance holds the estate the
    ///     descriptor named. Without these two, a compatible descriptor could be
    ///     satisfied by any conforming daemon holding any estate.
    ///
    /// A `tools` capability is also required: a daemon that does not serve the
    /// tool surface cannot answer anything a client would ask.
    enum HandshakeAdmission {
        case accepted(FirstPartyProviderCompatibility?)
        case providerIncompatible
        case failed
    }

    static func handshakeAgrees(
        _ caller: MootCaller,
        with descriptor: DaemonDescriptor,
        requiredFirstPartyProvider: FirstPartyProviderClientContract?
    ) async -> HandshakeAdmission {
        let params: JSONValue = .object([
            "protocolVersion": .string(descriptor.mcpProtocolVersion),
            "capabilities": .object([:]),
            "clientInfo": .object([
                "name": .string(DaemonContract.providerIdentifier),
                "version": .string(descriptor.binaryVersion),
            ]),
        ])
        guard let response = try? await caller.exchange(method: "initialize", params: params),
              case .result(let value) = response.payload,
              let result = value.objectValue else { return .failed }

        guard result["protocolVersion"]?.stringValue == descriptor.mcpProtocolVersion else { return .failed }
        guard let serverInfo = result["serverInfo"]?.objectValue,
              serverInfo["name"]?.stringValue == DaemonContract.serverName,
              serverInfo["version"]?.stringValue == descriptor.binaryVersion,
              serverInfo["instanceIdentifier"]?.stringValue == descriptor.instanceIdentifier.uuidString,
              serverInfo["estateIdentifier"]?.stringValue == descriptor.estateIdentifier.uuidString
        else { return .failed }
        guard result["capabilities"]?.objectValue?["tools"] != nil else { return .failed }

        let providerCompatibility: FirstPartyProviderCompatibility?
        if let requiredFirstPartyProvider {
            guard let verified = requiredFirstPartyProvider.validate(
                discovery: serverInfo["first_party_provider"]
            ) else { return .providerIncompatible }
            providerCompatibility = verified
        } else {
            providerCompatibility = nil
        }

        // Gate 4: MCP requires the client to confirm initialization before it
        // issues ordinary requests. It is a notification, so there is no reply
        // to check; a transport failure here fails the handshake.
        do {
            try await caller.notify(method: "notifications/initialized", params: nil)
        } catch {
            return .failed
        }
        return .accepted(providerCompatibility)
    }

    /// Gate 5: the dispatcher answers `ping` with a result rather than an error.
    ///
    /// Separate from `initialize`: that proves the daemon agrees about who it
    /// is, this proves it is currently serving. A daemon can pass the first and
    /// fail the second — mid-shutdown, or wedged behind a live socket.
    static func pingSucceeds(_ caller: MootCaller) async -> Bool {
        guard let response = try? await caller.exchange(method: "ping", params: nil),
              case .result = response.payload else { return false }
        return true
    }
}

#endif // os(macOS)
