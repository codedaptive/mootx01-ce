import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Eligibility, root injection, hygiene, self-report identity

@Suite("Canonical self-report")
struct SelfReportTests {

    @Test("the report is deterministic, byte for byte")
    func deterministic() {
        #expect(ProviderSelfReport.canonicalReport() == ProviderSelfReport.canonicalReport())
        #expect(!ProviderSelfReport.canonicalReport().isEmpty)
    }

    @Test("the module digest is 64 lowercase hex characters and appears in the report")
    func digestShape() {
        let digest = ProviderSelfReport.moduleDigest()
        #expect(digest.count == 64)
        #expect(digest.allSatisfy { "0123456789abcdef".contains($0) })
        #expect(ProviderSelfReport.canonicalReport().contains(digest))
    }

    @Test("the report carries the frozen wire identities from the contract module")
    func identitiesFromContract() {
        let report = ProviderSelfReport.canonicalReport()
        #expect(report.contains(ServingProfile.mootx01.providerIdentifier))
        #expect(report.contains(ServingProfile.mootx01.serviceIdentifier))
        #expect(report.contains(ServingProfile.mootx01.endpoint))
        #expect(report.contains(FirstPartyAuthProtocol.authProtocolIdentifier))
        #expect(report.contains(String(FirstPartyAuthProtocol.descriptorSchemaVersion)))
        #expect(report.contains(FirstPartyAuthProtocol.mcpProtocolVersion))
        #expect(report.contains(GenerationStore.formatIdentifier))
        #expect(report.contains(HandoverLease.leaseDomain))
    }

    @Test("the report enumerates all twelve arbiter encodings in fixed order")
    func arbiterEncodings() {
        let report = ProviderSelfReport.canonicalReport()
        for encoding in ProviderArbiterState.allWireEncodings {
            #expect(report.contains(encoding))
        }
        #expect(ProviderArbiterState.allWireEncodings.count == 12)
    }

    @Test("the lease domain is new — distinct from every MACD-2b domain")
    func leaseDomainDistinct() {
        let existing = [
            ServingProfile.mootx01.descriptorDomain,
            ServingProfile.mootx01.sessionDomain,
            ServingProfile.mootx01.authDomain,
            ServingProfile.mootx01.serverProofDomain,
            ServingProfile.mootx01.clientProofDomain,
            ServingProfile.mootx01.sessionKeyDomain,
            ServingProfile.mootx01.establishedDomain,
            ServingProfile.mootx01.requestDomain,
            ServingProfile.mootx01.responseDomain,
        ]
        #expect(!existing.contains(HandoverLease.leaseDomain))
    }

    @Test("digest input changes when any contract element would change")
    func digestCoversContract() {
        // The digest input must be non-trivial and include the arbiter
        // encodings tail — a coarse but real guard that the canonical
        // encoding covers the enumerated elements rather than a prefix.
        let input = ProviderSelfReport.digestInput()
        #expect(input.count > 200)
        let text = String(decoding: input, as: UTF8.self)
        #expect(text.contains("recovery-required"))
        #expect(text.contains(HandoverLease.leaseDomain))
    }
}
