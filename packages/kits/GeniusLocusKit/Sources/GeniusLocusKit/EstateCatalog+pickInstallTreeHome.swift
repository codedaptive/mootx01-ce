import Foundation

extension EstateCatalog {

    static func pickInstallTreeHome(environmentHome: String?, sandboxed: Bool, platformHome: String?) -> URL? {
        if !sandboxed, let home = environmentHome, isAbsolutePath(home) {
            return URL(fileURLWithPath: home, isDirectory: true)
        }
        guard let home = platformHome, isAbsolutePath(home) else { return nil }
        return URL(fileURLWithPath: home, isDirectory: true)
    }

    static func isAbsolutePath(_ path: String) -> Bool {
        path.unicodeScalars.first == "/"
    }
}
