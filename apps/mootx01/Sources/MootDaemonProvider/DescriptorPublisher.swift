import Foundation
import AriaMCP
import ServingLib

// MARK: - Atomic descriptor publication
//
// A descriptor on disk is a CLAIM other processes will read, so the publisher
// refuses to write one until every claim in it is proven: the lock is held,
// the injected estate authority has produced a ready proof for the SAME
// estate the descriptor names, the loopback bind has been read back from
// getsockname(2) and equals the exact contracted endpoint, and a complete
// authenticator advertises exactly the descriptor's capabilities. Publication
// is fsync + atomic rename; shutdown removes only the provider's OWN
// instance/generation match — never a blind unlink, because the file may by
// then belong to a successor (or an attacker may have substituted one, and
// deleting a foreign descriptor is a denial-of-service primitive).
//
// Port-squatter defense is the descriptor MAC plus the authenticated
// handshake — NEVER port liveness (port liveness never
// elects a winner). Nothing in DescriptorPublisher consults who holds the port.
//
// Schema 3: encode and decode carry a ProviderVersionVector companion alongside
// the FirstPartyDescriptor, and the schema-3 MAC covers both (see
// ProviderVersionVector). A schema-2 record decodes as nil (the exact-set check
// fails for 23 keys); its legacy classification lives in
// ProviderVersionVector.isLegacyDescriptor, not here (fail-closed).

/// Publishes and removes the on-disk first-party descriptor.
public struct DescriptorPublisher: Sendable {

    /// The wire spelling of the authenticated first-party capability. The
    /// spelling is fixed by ARIA_MCP_SPEC §first-party and emitted by
    /// AriaMCP `Server.initialize` (which carries it as a literal — there is
    /// no public constant to import, so the spelling is pinned here WITH its
    /// provenance rather than duplicated silently).
    public static let authenticatedFirstPartyCapability = "authenticated-first-party"

    /// The twenty-three schema-3 field names, sorted — the exact key set of a
    /// published record. Publication and decoding both enforce it.
    ///
    /// A schema-2 record's 16-key set does not pass the exact-set check; it
    /// decodes as nil (fail-closed).  Legacy classification of such a record is
    /// provided by ProviderVersionVector.isLegacyDescriptor.
    public static let fieldNames: Set<String> = [
        // Schema-2 fields (16)
        "schemaVersion", "providerIdentifier", "serviceIdentifier", "endpoint",
        "authProtocol", "authKeyIdentifier", "publishedAt", "instanceIdentifier",
        "estateIdentifier", "binaryVersion", "contractRevision", "mcpProtocolVersion",
        "capabilities", "credentialGeneration", "descriptorGeneration", "descriptorMAC",
        // Schema-3 additions (7) — ProviderVersionVector wire fields
        "providerReleaseGeneration",
        "managementRevisionMinimum", "managementRevisionMaximum",
        "dataPlaneRevisionMinimum", "dataPlaneRevisionMaximum",
        "estateSchemaMinimum", "estateSchemaMaximum",
    ]

    let descriptorFile: URL

    /// - Parameter descriptorFile: `ProviderRootLayout.descriptorFile`.
    ///
    /// No clock: `publishedAt` is stamped by the PROVIDER when it seals the
    /// descriptor (the field is inside the MAC, so the publisher could not
    /// restamp it without invalidating the record it was handed).
    public init(descriptorFile: URL) {
        self.descriptorFile = descriptorFile
    }

    /// Publish `descriptor` + `vector`, judging every precondition.
    ///
    /// - Parameters:
    ///   - descriptor: The record to publish. Its MAC must already be computed
    ///     as a schema-3 MAC (ProviderVersionVector.schema3MAC); schema, endpoint,
    ///     and identifier fields are re-judged here against `FirstPartyAuthProtocol`
    ///     constants.
    ///   - vector: The ProviderVersionVector companion. Its `hasEncodableFieldWidths`
    ///     must be true.
    ///   - lockProof: The held exclusive lock.
    ///   - estateReady: Injected estate-ready proof; must name the descriptor's estate.
    ///   - bind: The getsockname(2) readback; must equal the exact contracted endpoint.
    ///   - authenticator: Complete authenticator readiness; capabilities must equal
    ///     the descriptor's, and must include the authenticated first-party capability.
    /// - Throws: `DaemonProviderError.publishPreconditionFailed`.
    public func publish(
        _ descriptor: FirstPartyDescriptor,
        vector: ProviderVersionVector,
        lockProof: ProviderLockProof,
        estateReady: EstateReadyProof,
        bind: BindProof,
        authenticator: AuthenticatorReadiness
    ) throws {
        // A stale proof (its handle released) must never serialize anything.
        try lockProof.validate()
        // 1. The descriptor itself must be exactly the frozen contract.
        guard descriptor.schemaVersion == FirstPartyAuthProtocol.descriptorSchemaVersion,
              descriptor.providerIdentifier == ServingProfile.mootx01.providerIdentifier,
              descriptor.serviceIdentifier == ServingProfile.mootx01.serviceIdentifier,
              descriptor.endpoint == ServingProfile.mootx01.endpoint,
              descriptor.authProtocol == FirstPartyAuthProtocol.authProtocolIdentifier,
              descriptor.authKeyIdentifier == ServingProfile.mootx01.authKeyIdentifier,
              descriptor.contractRevision == FirstPartyAuthProtocol.contractRevision,
              descriptor.mcpProtocolVersion == FirstPartyAuthProtocol.mcpProtocolVersion,
              descriptor.descriptorMAC.count == FirstPartyAuthProtocol.macByteCount,
              descriptor.hasEncodableFieldWidths,
              vector.hasEncodableFieldWidths
        else {
            throw DaemonProviderError.publishPreconditionFailed(.descriptorMalformed)
        }
        // 2. The bind READBACK — not the intent — must be the exact endpoint.
        //    Host and port come from the contract constant, not literals, so
        //    the comparison can never drift from the endpoint it guards.
        guard let contracted = URL(string: ServingProfile.mootx01.endpoint),
              bind.host == contracted.host,
              Int(bind.port) == contracted.port
        else {
            throw DaemonProviderError.publishPreconditionFailed(.bindMismatch)
        }
        // 3. The estate proof must name the estate the descriptor claims.
        guard estateReady.estateIdentifier == descriptor.estateIdentifier else {
            throw DaemonProviderError.publishPreconditionFailed(.estateNotReady)
        }
        // 4. The authenticator must be complete and advertise EXACTLY the
        //    descriptor's capabilities — an over- or under-claiming record
        //    would tell clients something the lane will not honor.
        guard authenticator.capabilities == descriptor.capabilities.sorted(),
              authenticator.capabilities.contains(Self.authenticatedFirstPartyCapability)
        else {
            throw DaemonProviderError.publishPreconditionFailed(.authenticatorIncomplete)
        }
        // A serialization failure yields empty bytes; publishing an empty
        // record would be a self-inflicted substitution. Refuse instead.
        let encoded = Self.encode(descriptor, vector: vector)
        guard !encoded.isEmpty else {
            throw DaemonProviderError.publishPreconditionFailed(.descriptorMalformed)
        }
        try SecureFiles.atomicReplace(encoded, at: descriptorFile)
    }
}
