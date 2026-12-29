#if os(macOS)
import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test(arguments: [
        (EstateOpenPosture.PostureMismatch.encryptedDeclaredOnTransientEstate,
         "mootx01 upgrade: estate posture refused: the estate's manifest declares an encrypted estate, but the estate is transient: a transient estate carries no key and is never encrypted. Nothing was created or written: open it as a registered estate."),
        (.plaintextRequestedOnNonPlaintextFile,
         "mootx01 upgrade: estate posture refused: the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.")
    ])
    func postureRefusalLine(mismatch: EstateOpenPosture.PostureMismatch, expected: String) {
        #expect(UpgradeCommand.postureRefusalLine(mismatch) == expected)
    }

    /// A transient record cannot adopt the manifest's encrypted declaration.
    @Test func transientEncryptedDeclarationRefused() throws {
        let scratch = try RefreshManifestScratch(kind: .transient)
        defer { scratch.tearDown() }
        try writeDeclaration(for: scratch.record, encryption: .encrypted, format: .current)
        let before = try Data(contentsOf: scratch.record.manifestURL)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission, now: Self.now, provideKey: nil)

        #expect(try Data(contentsOf: scratch.record.manifestURL) == before)
        guard case .writeFailed(let error) = outcome else {
            Issue.record("expected writeFailed, got \(outcomeLabel(outcome))")
            return
        }
        #expect(error as? EstateOpenPosture.PostureMismatch == .encryptedDeclaredOnTransientEstate)
    }
}
#endif
