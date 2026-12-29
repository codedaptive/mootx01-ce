import Foundation

extension Installer {
    @discardableResult
    public static func placeMootAIBinary(sourcePath: String, homeDirectory: URL) throws -> String? {
        let fm = FileManager.default
        guard fm.fileExists(atPath: sourcePath) else { return nil }
        let binDir = MootPaths.installedBinaryDirURL(homeDirectory: homeDirectory)
        let destURL = binDir.appendingPathComponent("mootai", isDirectory: false)
        let realSource = URL(fileURLWithPath: sourcePath).resolvingSymlinksInPath()

        try fm.createDirectory(at: binDir, withIntermediateDirectories: true)
        if realSource.standardizedFileURL.path != destURL.resolvingSymlinksInPath().standardizedFileURL.path {
            if fm.fileExists(atPath: destURL.path)
                || (try? fm.destinationOfSymbolicLink(atPath: destURL.path)) != nil {
                try fm.removeItem(at: destURL)
            }
            try fm.copyItem(at: realSource, to: destURL)
        }
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: destURL.path)
        return destURL.path
    }
}
