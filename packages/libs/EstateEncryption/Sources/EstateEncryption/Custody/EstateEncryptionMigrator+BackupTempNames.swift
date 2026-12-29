import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    static func listBackupTempNames(
        in folder: URL, recordName: String, recordPath: String
    ) throws -> [String] {
        guard let stream = opendir(folder.path) else {
            let code = errno
            if code == ENOENT { return [] }
            throw MigrationError.installKeyUnavailable(
                path: recordPath, detail: "remove the key backup: \(osErrorText(code: code))")
        }
        defer { closedir(stream) }
        var names: [String] = []
        while true {
            errno = 0
            guard let entry = readdir(stream) else {
                let code = errno
                if code != 0 {
                    throw MigrationError.installKeyUnavailable(
                        path: recordPath,
                        detail: "remove the key backup: \(osErrorText(code: code))")
                }
                break
            }
            let name: [UInt8] = withUnsafeBytes(of: entry.pointee.d_name) { raw in
                Array(raw.prefix(while: { $0 != 0 }))
            }
            if isBackupTempName(name, recordName: recordName) {
                let tempName = String(decoding: name, as: UTF8.self)
                let tempURL = folder.appendingPathComponent(tempName)
                switch lstatKind(tempURL) {
                case .success(.absent):
                    continue
                case .success(.regular):
                    names.append(tempName)
                case .success(.occupied):
                    throw MigrationError.installKeyUnavailable(
                        path: tempURL.path, detail: InstallKeyPhrase.stagingTempNotRegular)
                case .failure(let error):
                    throw MigrationError.installKeyUnavailable(
                        path: tempURL.path,
                        detail: InstallKeyPhrase.stagingTempUninspectable(osErrorText(error)))
                }
            }
        }
        return names
    }

    private static func isBackupTempName(_ name: [UInt8], recordName: String) -> Bool {
        let prefix = Array(".\(recordName).".utf8)
        let suffix = Array(".tmp".utf8)
        let hexStart = prefix.count
        guard name.count == hexStart + 16 + suffix.count,
            name.starts(with: prefix),
            name.suffix(suffix.count).elementsEqual(suffix)
        else { return false }
        return name[hexStart..<(hexStart + 16)].allSatisfy { byte in
            (0x30...0x39).contains(byte) || (0x61...0x66).contains(byte)
        }
    }
}
#endif
