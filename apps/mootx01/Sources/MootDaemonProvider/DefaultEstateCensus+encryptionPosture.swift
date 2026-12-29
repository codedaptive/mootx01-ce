import Foundation
import GeniusLocusKit

extension DefaultEstateCensus {

    public static func encryptionPosture(
        ofMainAt url: URL, recorded: EstateManifest.Encryption?
    ) -> EncryptionPosture {
        let fd: Int32?
        do {
            fd = try SecureFiles.openValidatedIfExists(url, flags: O_RDONLY)
        } catch {
            return .unreadable
        }
        guard let fd else { return .unreadable }
        defer { close(fd) }
        var header = [UInt8](repeating: 0, count: 16)
        let count = read(fd, &header, 16)
        guard count == 16 else { return .unreadable }
        let plaintextMagic = header == sqliteMagic
        if recorded == .off { return plaintextMagic ? .off : .contradictsManifest }
        return plaintextMagic ? .plaintext : .encrypted
    }
}
