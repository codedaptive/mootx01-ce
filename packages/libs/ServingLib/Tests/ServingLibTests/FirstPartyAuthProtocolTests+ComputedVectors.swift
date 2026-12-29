import Testing
import Foundation
import ServingLib
import ServingLibTestSupport
import SubstrateKernel

extension FirstPartyAuthProtocolTests {

    static func computedVectors() -> [String: Any] {
        let profile = ServingProfile.mootx01
        let root = fixedRoot
        let descriptorKey = FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: profile)

        var descriptor = vectorDescriptor(mac: [])
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: descriptorKey, data: descriptor.macInput(profile: profile)
        )
        let digest = descriptor.digest(profile: profile)

        let clientNonce = [UInt8](repeating: 0xC1, count: 32)
        let serverNonce = [UInt8](repeating: 0x53, count: 32)
        let sessionID = [UInt8](repeating: 0x07, count: 16)
        let issuedAt: UInt64 = 1_766_000_100
        let idleExpiry = issuedAt + FirstPartyAuthProtocol.sessionIdleTimeout
        let absoluteExpiry = issuedAt + FirstPartyAuthProtocol.sessionAbsoluteTimeout

        let transcript = FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: digest,
            providerIdentifier: descriptor.providerIdentifier,
            serviceIdentifier: descriptor.serviceIdentifier,
            endpoint: descriptor.endpoint,
            instanceIdentifier: descriptor.instanceIdentifier,
            estateIdentifier: descriptor.estateIdentifier,
            binaryVersion: descriptor.binaryVersion,
            descriptorSchemaVersion: descriptor.schemaVersion,
            contractRevision: descriptor.contractRevision,
            mcpProtocolVersion: descriptor.mcpProtocolVersion,
            credentialGeneration: descriptor.credentialGeneration,
            descriptorGeneration: descriptor.descriptorGeneration,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            sessionIdentifier: sessionID,
            issuedAt: issuedAt,
            idleExpiry: idleExpiry,
            absoluteExpiry: absoluteExpiry,
            profile: profile
        )

        let inputs = ComputedVectorInputs(
            profile: profile,
            descriptorKey: descriptorKey,
            descriptor: descriptor,
            digest: digest,
            clientNonce: clientNonce,
            serverNonce: serverNonce,
            sessionID: sessionID,
            issuedAt: issuedAt,
            idleExpiry: idleExpiry,
            absoluteExpiry: absoluteExpiry,
            transcript: transcript,
            authKey: FirstPartyAuthProtocol.authKey(installationRoot: root, descriptorDigest: digest, profile: profile),
            sessionKey: FirstPartyAuthProtocol.sessionKey(installationRoot: root, transcript: transcript, profile: profile)
        )

        return [
            "vectorVersion": 1,
            "authProtocol": FirstPartyAuthProtocol.authProtocolIdentifier,
            "note": "Language-neutral golden vectors for the MOOTx01 first-party authenticated wire. "
                + "Swift emits and verifies these; the Rust test recomputes them independently. "
                + "The installation root here is a fixed non-secret test value.",
            "installationRootHex": hex(root),
            "descriptor": descriptorVectors(inputs),
            "session": sessionVectors(inputs),
            "requests": requestVectors(inputs),
            "responses": responseVectors(inputs),
            "negative": negativeVectors(inputs),
        ]
    }
}
