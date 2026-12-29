import GeniusLocusKit

extension UpgradeCommand {
    static func keptDeclaration(
        for fileState: EstateOpenPosture.FileState, declared: EstateManifest.Encryption?
    ) -> EstateManifest.Encryption? {
        fileState == .ciphertext && declared == .plaintext ? nil : declared
    }
}
