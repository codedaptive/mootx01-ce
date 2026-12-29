import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Descriptor publication
//
// Shared helpers: DescriptorPublisherSupport.swift.

@Suite("Shutdown removal (Perkins P8: remove own only)")
struct DescriptorRemovalTests {

    private func published(
        _ descriptor: FirstPartyDescriptor,
        vector: ProviderVersionVector = .current
    ) -> (ScratchDirectory, DescriptorPublisher, URL) {
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("daemon-descriptor.v3.json")
        try! DescriptorPublisher.encode(descriptor, vector: vector).write(to: file)
        return (scratch, DescriptorPublisher(descriptorFile: file), file)
    }

    @Test("own instance and generation match removes the record")
    func removesOwn() throws {
        let own = sealedDescriptor(descriptorGeneration: 7)
        let (scratch, publisher, file) = published(own)
        defer { withExtendedLifetime(scratch) {} }
        let outcome = try publisher.removeOwnDescriptor(
            instanceIdentifier: own.instanceIdentifier, descriptorGeneration: 7
        )
        #expect(outcome == .removedOwn)
        #expect(!FileManager.default.fileExists(atPath: file.path))
    }

    @Test("a foreign instance is left in place — substitution defense")
    func leavesForeignInstance() throws {
        let foreign = sealedDescriptor(instance: UUID())
        let (scratch, publisher, file) = published(foreign)
        defer { withExtendedLifetime(scratch) {} }
        let outcome = try publisher.removeOwnDescriptor(
            instanceIdentifier: UUID(), descriptorGeneration: foreign.descriptorGeneration
        )
        #expect(outcome == .leftForeign)
        #expect(FileManager.default.fileExists(atPath: file.path))
    }

    @Test("a different generation is left in place — a successor already republished")
    func leavesNewerGeneration() throws {
        let own = sealedDescriptor(descriptorGeneration: 9)
        let (scratch, publisher, file) = published(own)
        defer { withExtendedLifetime(scratch) {} }
        let outcome = try publisher.removeOwnDescriptor(
            instanceIdentifier: own.instanceIdentifier, descriptorGeneration: 8
        )
        #expect(outcome == .leftForeign)
        #expect(FileManager.default.fileExists(atPath: file.path))
    }

    @Test("an undecodable record is left in place — never a blind unlink")
    func leavesGarbage() throws {
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("daemon-descriptor.v3.json")
        try Data("squatter garbage".utf8).write(to: file)
        let publisher = DescriptorPublisher(descriptorFile: file)
        let outcome = try publisher.removeOwnDescriptor(instanceIdentifier: UUID(), descriptorGeneration: 1)
        #expect(outcome == .leftForeign)
        #expect(FileManager.default.fileExists(atPath: file.path))
    }

    @Test("a schema-2 (legacy) record is left in place — decode returns nil for 16-key records")
    func legacyRecordLeftForeign() throws {
        // A schema-2 record on disk: the schema-3 decoder returns nil (exact-set
        // check against 23-key fieldNames fails), so removeOwnDescriptor cannot
        // match it — correct fail-closed DARK behaviour.
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("daemon-descriptor.v2.json")
        let schema2Object: [String: Any] = [
            "schemaVersion": 2, "providerIdentifier": "com.mootx01.mgr",
            "serviceIdentifier": "com.mootx01.daemon",
            "endpoint": "http://127.0.0.1:4242/mcp/first-party",
            "authProtocol": "hmac-sha256-hkdf-v1", "authKeyIdentifier": "installation-root-v1",
            "publishedAt": NSNumber(value: 1_700_000_000 as UInt64),
            "instanceIdentifier": "CCCCCCCC-0000-0000-0000-000000000003",
            "estateIdentifier": "AAAAAAAA-0000-0000-0000-000000000001",
            "binaryVersion": "1.0.0", "contractRevision": 2, "mcpProtocolVersion": "2025-11-25",
            "capabilities": ["authenticated-first-party"], "credentialGeneration": "1",
            "descriptorGeneration": "1", "descriptorMAC": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==",
        ]
        let data = (try? JSONSerialization.data(withJSONObject: schema2Object, options: [.sortedKeys])) ?? Data()
        try data.write(to: file)
        let publisher = DescriptorPublisher(descriptorFile: file)
        // The instance/generation don't matter — the schema-2 record cannot be decoded.
        let outcome = try publisher.removeOwnDescriptor(
            instanceIdentifier: UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!,
            descriptorGeneration: 1
        )
        #expect(outcome == .leftForeign)
        #expect(FileManager.default.fileExists(atPath: file.path))
    }

    @Test("a symlinked descriptor record is never read as the published one — left in place")
    func symlinkedRecordLeft() throws {
        let scratch = ScratchDirectory()
        let own = sealedDescriptor(descriptorGeneration: 3)
        // The REAL record lives elsewhere; the descriptor path is a symlink
        // to it. Reading through the link would let an attacker point the
        // provider's own-record check at content they control — the
        // O_NOFOLLOW read refuses, and nothing is unlinked.
        let elsewhere = scratch.url.appendingPathComponent("elsewhere.json")
        try DescriptorPublisher.encode(own, vector: .current).write(to: elsewhere)
        let file = scratch.url.appendingPathComponent("daemon-descriptor.v3.json")
        try FileManager.default.createSymbolicLink(at: file, withDestinationURL: elsewhere)
        let publisher = DescriptorPublisher(descriptorFile: file)
        let outcome = try publisher.removeOwnDescriptor(
            instanceIdentifier: own.instanceIdentifier, descriptorGeneration: 3
        )
        #expect(outcome == .leftForeign)
        #expect(FileManager.default.fileExists(atPath: elsewhere.path))
        // The link itself is also still there: no blind unlink of any kind.
        #expect((try? FileManager.default.destinationOfSymbolicLink(atPath: file.path)) != nil)
    }

    @Test("absence reports absent")
    func absent() throws {
        let scratch = ScratchDirectory()
        let publisher = DescriptorPublisher(descriptorFile: scratch.url.appendingPathComponent("none.json"))
        #expect(try publisher.removeOwnDescriptor(instanceIdentifier: UUID(), descriptorGeneration: 1) == .absent)
    }
}
