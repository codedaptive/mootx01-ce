import Foundation

extension VendoredEngineVersion {
    init(header: String, headerPath: String, amalgamation: String, amalgamationPath: String) throws {
        let numberText = try vendoredDefine("SQLITE_VERSION_NUMBER", in: header, file: headerPath)
        guard let number = Int32(numberText) else {
            throw LoadError.notAnInt32(name: "SQLITE_VERSION_NUMBER", value: numberText, file: headerPath)
        }
        let cipherNumber = try vendoredDefine("CIPHER_VERSION_NUMBER", in: amalgamation, file: amalgamationPath)
        let cipherBuild = try vendoredDefine("CIPHER_VERSION_BUILD", in: amalgamation, file: amalgamationPath)
        self.init(
            sqliteVersion: try vendoredDefine("SQLITE_VERSION", in: header, file: headerPath)
                .trimmingCharacters(in: CharacterSet(charactersIn: "\"")),
            sqliteVersionNumber: number,
            cipherVersion: "\(cipherNumber) \(cipherBuild)"
        )
    }
}
