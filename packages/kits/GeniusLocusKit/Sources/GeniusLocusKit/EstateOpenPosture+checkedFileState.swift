import Foundation

extension EstateOpenPosture {
    /// Check the same file state the resolver will use, before off or a harness key can bypass it.
    static func checkedFileState(at databaseURL: URL, declared: EstateManifest.Encryption?) throws -> FileState {
        let file = fileState(at: databaseURL)
        if file == .ciphertext, let declared, declared == .plaintext || declared == .off {
            throw Error.declarationContradictsEncryptedFile(databaseURL: databaseURL, declared: declared)
        }
        return file
    }
}
