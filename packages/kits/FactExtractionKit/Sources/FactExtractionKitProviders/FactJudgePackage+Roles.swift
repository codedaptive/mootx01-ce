import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactJudgePackage {
    static let coreAIRoles = ["model": true, "tokenizer": false]

    /// A package-relative path: `/`-separated, with no empty, `.` or `..`
    /// component (so no leading `/`), and no `\`.
    static func isPackagePath(_ path: String) -> Bool {
        !path.contains("\\") && path.split(separator: "/", omittingEmptySubsequences: false).allSatisfy { !$0.isEmpty && $0 != "." && $0 != ".." }
    }

    static func checkRoles(_ manifest: Manifest) throws -> [String: String] {
        guard let files = manifest.files else { throw FactExtractionError.invalidRequest("judge package names no files") }
        let roles = coreAIRoles
        guard Set(files.keys) == Set(roles.keys) else { throw FactExtractionError.invalidRequest("judge files name the wrong roles") }
        for (role, path) in files {
            guard isPackagePath(path) else { throw FactExtractionError.invalidRequest("judge files name an invalid path") }
            guard !namesReceipt(path) else { throw FactExtractionError.invalidRequest("judge package role names the export receipt") }
            let pinned = roles[role]!
                ? manifest.files_sha256[path] == nil && manifest.files_sha256.keys.contains { $0.hasPrefix(path + "/") }
                : manifest.files_sha256[path] != nil
            guard pinned else { throw FactExtractionError.invalidRequest("judge files name a file files_sha256 does not pin") }
        }
        return files
    }

    static func namesReceipt(_ path: String) -> Bool {
        let fold = { (text: String) in text.utf8.map { (65...90).contains($0) ? $0 + 32 : $0 } }
        return fold(path) == fold(ModelReceiptFile.fileName)
    }
}
