#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("RequestedPostureRefusal", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct RequestedPostureRefusal {
    @Test(arguments: [
        (EstateManifest.Encryption?.some(.encrypted), false, EstateOpenPosture.PostureMismatch?.some(.encryptedRequestedOnPlaintextFile)),
        (.some(.plaintext), true, .some(.plaintextRequestedOnNonPlaintextFile)),
        (.some(.plaintext), false, nil),
        (nil, false, nil),
    ])
    func require(declaration: EstateManifest.Encryption?, nonPlaintext: Bool,
                 expected: EstateOpenPosture.PostureMismatch?) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try scratch.addEstate("posture", manifest: false)
        _ = try await FormatStampFixture.provisionCurrent(at: record.directory, name: record.name)
        if nonPlaintext {
            try Data("not a plaintext SQLite database".utf8).write(to: record.databaseURL)
        }
        if let declaration {
            try EstateCatalog.writeManifest(
                EstateManifest(name: record.name, schemaVersion: GeniusLocusKitSchema.version,
                               formatVersion: .current, encryption: declaration,
                               created: "2026-10-14T00:00:00Z"), to: record)
        }
        do {
            if let declaration {
                _ = try EstateOpenPosture.requireRequestedPosture(
                    declared: declaration, for: record, custody: KeychainEstateKeyCustody())
            } else {
                let resolved = try ServeCommand.resolveAtRestPosture(for: record)
                #expect(resolved.declaration == nil)
            }
            #expect(expected == nil)
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            #expect(mismatch == expected)
        } catch {
            Issue.record("unexpected error: \(error)")
        }
    }
}
#endif
