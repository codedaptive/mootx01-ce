import EstateEncryption
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// The stderr text the binary must print when the library refuses `path` under `keyHex`: the
/// error's description and a newline. The test asks the library in-process for that description,
/// so the expected bytes are the library's own. A fixture that verifies fails the test here.
public func libraryFailureLine(atPath path: String, keyHex: String) throws -> String {
    var thrown: (any Error)?
    do {
        _ = try Migrator.verificationCounts(atPath: path, keyHex: keyHex)
    } catch {
        thrown = error
    }
    let error = try #require(thrown, "the library must refuse \(path) under the key")
    return "\(error)\n"
}
