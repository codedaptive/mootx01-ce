import Foundation

extension EstateCatalog {

    public static func refuseInsideInstallTree(_ path: URL) throws(EstateCatalogError) {
        try refuseInsideInstallTree(path, home: installTreeHome)
    }
}
