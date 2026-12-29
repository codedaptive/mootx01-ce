import CryptoKit
import Foundation

extension ModelPackageDescriptor {
    /// Checks the identity, then reads every asset file in full and checks it against its
    /// pin. Each file is hashed in 1 MiB chunks. A file that is missing or unreadable, that
    /// holds more bytes than its pinned count, or whose size or SHA-256 differs, fails. When
    /// `tokenizerHash` is set, one asset must match it and have a name containing
    /// "tokenizer" (case-insensitive).
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` from `validateIdentity()`, or
    ///   `RuntimeFailure.assetMismatch` for a file that fails its pin or the tokenizer rule.
    public func validateAssets() throws {
        try validateIdentity()
        for asset in assets {
            guard let handle = FileHandle(forReadingAtPath: asset.path) else { throw RuntimeFailure.assetMismatch }
            defer { try? handle.close() }
            var sha = SHA256(); var count: Int64 = 0
            while true {
                // Each iteration reads at most 1 MiB and hashes it inside its own autorelease pool. FileHandle returns the
                // bytes as an autoreleased object, and the pool drains that object when the iteration ends, before the next
                // read. The pool bounds one iteration's temporaries; it does not promise that resident memory equals one chunk.
                let done = try autoreleasepool { () throws -> Bool in
                    let chunk: Data
                    do { chunk = try handle.read(upToCount: 1 << 20) ?? Data() }
                    catch { throw RuntimeFailure.assetMismatch }
                    if chunk.isEmpty { return true }
                    count += Int64(chunk.count); sha.update(data: chunk)
                    if count > asset.bytes { throw RuntimeFailure.assetMismatch }
                    return false
                }
                if done { break }
            }
            let digest = sha.finalize().map { String(format: "%02x", $0) }.joined()
            guard count == asset.bytes, digest == asset.sha256 else { throw RuntimeFailure.assetMismatch }
        }
        if !tokenizerHash.isEmpty && !assets.contains(where: { $0.sha256 == tokenizerHash && $0.name.lowercased().contains("tokenizer") }) {
            throw RuntimeFailure.assetMismatch
        }
    }
}
