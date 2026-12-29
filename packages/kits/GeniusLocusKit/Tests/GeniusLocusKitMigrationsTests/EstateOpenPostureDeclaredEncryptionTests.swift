// This file imports GeniusLocusKit without @testable and proves the mapping only.
// A test inside the package cannot prove the function is `public`, because
// `package` symbols also compile here; the proof of public is the mootx01 path-10 build.
import GeniusLocusKit
import PersistenceKit
import Testing

@Suite("EstateOpenPosture: the manifest encryption mapped from each requested mode (mapping only, not visibility)")
struct EstateOpenPostureDeclaredEncryptionTests {

    @Test(arguments: [
        (EncryptionMode.plaintext, EstateManifest.Encryption.plaintext),
        (EncryptionMode.off, EstateManifest.Encryption.off),
        (EncryptionMode.rowEncryption, EstateManifest.Encryption.encrypted),
        (EncryptionMode.fullDatabase, EstateManifest.Encryption.encrypted),
    ])
    func declaredEncryptionMapsEachMode(mode: EncryptionMode, expected: EstateManifest.Encryption) {
        #expect(EstateOpenPosture.declaredEncryption(for: EstateEncryptionConfig(mode)) == expected)
    }
}
