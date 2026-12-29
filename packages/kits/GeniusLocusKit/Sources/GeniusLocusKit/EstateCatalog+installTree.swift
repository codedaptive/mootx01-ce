import Foundation

extension EstateCatalog {

    public static func installTree() -> URL? {
        installTree(home: installTreeHome)
    }

    static func installTree(home: URL?) -> URL? {
        guard let homeText = home?.relativePath, isAbsolutePath(homeText) else { return nil }
        return URL(fileURLWithPath: homeText, isDirectory: true).appendingPathComponent(installTreeFolder, isDirectory: true)
    }
}
