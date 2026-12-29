import Foundation
import Testing
import MootProductIdentityTestSupport

func canonicalPath(_ path: String) throws -> String {
    let canonical = try #require(realpath(path, nil))
    defer { free(canonical) }
    return String(cString: canonical)
}

func canonicalDirectory(in scratch: ScratchDirectories) throws -> URL {
    URL(fileURLWithPath: try canonicalPath(scratch.makeDirectory().path))
}
