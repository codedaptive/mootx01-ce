// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

extension FirstPartyDaemonAuthenticator {

    /// Convert a client descriptor into the canonical protocol form.
    ///
    /// The two types exist separately on purpose: `DaemonDescriptor` is the
    /// app's decoded view with a `URL` and a `Set` of capabilities, while
    /// `FirstPartyDescriptor` is the canonicalization input whose field types
    /// are fixed by the wire contract. Converting explicitly is what keeps a
    /// `Set`'s iteration order from ever reaching a MAC input.
    public static func canonical(_ descriptor: DaemonDescriptor) -> FirstPartyDescriptor {
        FirstPartyDescriptor(
            schemaVersion: descriptor.schemaVersion,
            providerIdentifier: descriptor.providerIdentifier,
            serviceIdentifier: descriptor.serviceIdentifier,
            endpoint: descriptor.endpoint.absoluteString,
            authProtocol: descriptor.authProtocol,
            authKeyIdentifier: descriptor.authKeyIdentifier,
            publishedAt: descriptor.publishedAt,
            instanceIdentifier: descriptor.instanceIdentifier,
            estateIdentifier: descriptor.estateIdentifier,
            binaryVersion: descriptor.binaryVersion,
            contractRevision: descriptor.contractRevision,
            mcpProtocolVersion: descriptor.mcpProtocolVersion,
            capabilities: descriptor.capabilities.map(\.rawValue).sorted(),
            credentialGeneration: descriptor.credentialGeneration,
            descriptorGeneration: descriptor.descriptorGeneration,
            descriptorMAC: descriptor.descriptorMAC
        )
    }
}

#endif // os(macOS)
