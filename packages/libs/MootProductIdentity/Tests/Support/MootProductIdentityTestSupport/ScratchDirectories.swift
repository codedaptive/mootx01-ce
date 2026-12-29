import Foundation

package final class ScratchDirectories {
    private var paths: [URL] = []

    package init() {}

    package func makeDirectory() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("com.mootx01.mpi-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        paths.append(dir)
        return dir
    }

    package func removeAll() {
        let fm = FileManager.default
        for path in paths {
            try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: path.path)
            try? fm.removeItem(at: path)
        }
        paths.removeAll()
    }
}
