import Foundation

struct InstallTreeScratchHome {
    let root: URL

    var home: URL { root.appendingPathComponent("home", isDirectory: true) }
    var tree: String { home.path + "/.mootx01" }

    init() throws {
        let created = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-install-tree-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: created, withIntermediateDirectories: true)
        guard let real = realpath(created.path, nil) else {
            try? FileManager.default.removeItem(at: created)
            throw CocoaError(.fileNoSuchFile)
        }
        defer { free(real) }
        root = URL(fileURLWithPath: String(cString: real), isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
    }

    func directory(_ relative: String) -> URL {
        root.appendingPathComponent(relative, isDirectory: true)
    }

    func tearDown() {
        try? FileManager.default.removeItem(at: root)
    }
}
