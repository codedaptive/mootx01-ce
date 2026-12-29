import Foundation
import GeniusLocusKit

extension ServeCommand {
    static func creationNotice(for estate: EstateRecord, posture: EstateOpenPosture.Posture) -> String? {
        switch posture {
        case .newPlaintextDeclared:
            return "mootx01 serve: creating estate UNENCRYPTED — its manifest \(estate.manifestURL.path) declares plaintext. Run `mootx01 upgrade` to encrypt."
        case .off:
            let state = EstateOpenPosture.fileState(at: estate.databaseURL)
            guard state == .absent || state == .empty else { return nil }
            return UnencryptedCreation.off.notice(command: "serve", name: estate.name, directory: estate.directory)
        case .newEncrypted, .existingEncrypted, .existingPlaintext:
            return nil
        }
    }
}
