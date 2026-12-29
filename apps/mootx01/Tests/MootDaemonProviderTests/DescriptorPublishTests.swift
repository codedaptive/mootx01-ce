// One suite's tests (164 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Descriptor publication
//
// Shared helpers: DescriptorPublisherSupport.swift.

@Suite("Descriptor publication preconditions (Perkins P8)")
struct DescriptorPublishTests {

    private func makePublisher() -> (ScratchDirectory, DescriptorPublisher, URL, ProviderLockHandle) {
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("daemon-descriptor.v3.json")
        let publisher = DescriptorPublisher(descriptorFile: file)
        let handle = try! ProviderLock.acquire(at: scratch.url.appendingPathComponent("provider.lock"))
        return (scratch, publisher, file, handle)
    }

    private var estateProof: EstateReadyProof {
        EstateReadyProof(
            estateIdentifier: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
            schemaVersion: 12
        )
    }

    private var readiness: AuthenticatorReadiness {
        AuthenticatorReadiness(capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"])
    }

    @Test("a fully proven publication writes the record atomically")
    func provenPublish() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        let descriptor = sealedDescriptor(vector: vector)
        try publisher.publish(
            descriptor, vector: vector, lockProof: handle.proof,
            estateReady: estateProof,
            bind: BindProof(host: "127.0.0.1", port: 4242),
            authenticator: readiness
        )
        let decoded = DescriptorPublisher.decode(try Data(contentsOf: file))
        #expect(decoded?.descriptor == descriptor)
        #expect(decoded?.vector == vector)
        handle.release()
    }

    @Test("republication atomically replaces the record")
    func replace() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        try publisher.publish(
            sealedDescriptor(descriptorGeneration: 1, vector: vector), vector: vector,
            lockProof: handle.proof,
            estateReady: estateProof, bind: BindProof(host: "127.0.0.1", port: 4242),
            authenticator: readiness
        )
        let second = sealedDescriptor(descriptorGeneration: 2, vector: vector)
        try publisher.publish(
            second, vector: vector, lockProof: handle.proof,
            estateReady: estateProof, bind: BindProof(host: "127.0.0.1", port: 4242),
            authenticator: readiness
        )
        #expect(DescriptorPublisher.decode(try Data(contentsOf: file))?.descriptor.descriptorGeneration == 2)
        _ = second
        handle.release()
    }

    @Test("a bind readback that is not exactly the contracted endpoint refuses")
    func bindMismatch() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        for bad in [BindProof(host: "0.0.0.0", port: 4242),
                    BindProof(host: "127.0.0.1", port: 4243),
                    BindProof(host: "localhost", port: 4242),
                    BindProof(host: "::1", port: 4242)] {
            #expect(throws: DaemonProviderError.publishPreconditionFailed(.bindMismatch)) {
                try publisher.publish(
                    sealedDescriptor(vector: vector), vector: vector,
                    lockProof: handle.proof,
                    estateReady: estateProof, bind: bad, authenticator: readiness
                )
            }
        }
        #expect(!FileManager.default.fileExists(atPath: file.path))
        handle.release()
    }

    @Test("an estate proof for a different estate refuses")
    func estateMismatch() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        #expect(throws: DaemonProviderError.publishPreconditionFailed(.estateNotReady)) {
            try publisher.publish(
                sealedDescriptor(vector: vector), vector: vector,
                lockProof: handle.proof,
                estateReady: EstateReadyProof(estateIdentifier: UUID(), schemaVersion: 12),
                bind: BindProof(host: "127.0.0.1", port: 4242),
                authenticator: readiness
            )
        }
        #expect(!FileManager.default.fileExists(atPath: file.path))
        handle.release()
    }

    @Test("an incomplete authenticator refuses: missing capability or capability disagreement")
    func authenticatorIncomplete() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        // Missing the authenticated-first-party capability entirely.
        #expect(throws: DaemonProviderError.publishPreconditionFailed(.authenticatorIncomplete)) {
            try publisher.publish(
                sealedDescriptor(vector: vector), vector: vector,
                lockProof: handle.proof,
                estateReady: estateProof, bind: BindProof(host: "127.0.0.1", port: 4242),
                authenticator: AuthenticatorReadiness(capabilities: ["resident-estate", "tool-surface"])
            )
        }
        // Capabilities that disagree with the descriptor's.
        #expect(throws: DaemonProviderError.publishPreconditionFailed(.authenticatorIncomplete)) {
            try publisher.publish(
                sealedDescriptor(vector: vector), vector: vector,
                lockProof: handle.proof,
                estateReady: estateProof, bind: BindProof(host: "127.0.0.1", port: 4242),
                authenticator: AuthenticatorReadiness(capabilities: ["authenticated-first-party"])
            )
        }
        #expect(!FileManager.default.fileExists(atPath: file.path))
        handle.release()
    }

    @Test("a malformed descriptor refuses: wrong schema, wrong endpoint, wrong identity, wrong MAC width")
    func malformedDescriptorRefused() throws {
        let (scratch, publisher, file, handle) = makePublisher()
        defer { withExtendedLifetime(scratch) {} }
        let vector = ProviderVersionVector.current
        var wrongSchema = sealedDescriptor(vector: vector)
        wrongSchema.schemaVersion = 1
        var wrongEndpoint = sealedDescriptor(vector: vector)
        wrongEndpoint.endpoint = "http://localhost:4242/mcp/first-party"
        var wrongProvider = sealedDescriptor(vector: vector)
        wrongProvider.providerIdentifier = "com.evil.mgr"
        var wrongMAC = sealedDescriptor(vector: vector)
        wrongMAC.descriptorMAC = [1, 2, 3]
        for bad in [wrongSchema, wrongEndpoint, wrongProvider, wrongMAC] {
            #expect(throws: DaemonProviderError.publishPreconditionFailed(.descriptorMalformed)) {
                try publisher.publish(
                    bad, vector: vector, lockProof: handle.proof,
                    estateReady: estateProof, bind: BindProof(host: "127.0.0.1", port: 4242),
                    authenticator: readiness
                )
            }
        }
        #expect(!FileManager.default.fileExists(atPath: file.path))
        handle.release()
    }
}
