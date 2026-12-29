import CryptoKit
import Foundation
import ModelRuntimeKit

public func tinyAsset(_ name: String, _ url: URL) throws -> ModelAsset {
    let bytes = try Data(contentsOf: url)
    return ModelAsset(name: name, path: url.path,
                      sha256: SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined(),
                      bytes: Int64(bytes.count))
}
