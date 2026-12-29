import Foundation

extension EstateCatalog {

    static func refuseInsideInstallTree(_ path: URL, home: URL?) throws(EstateCatalogError) {
        guard let home, let tree = installTree(home: home) else { return }
        let pathParts = splitPath(absoluteText(path))
        let resolvedPath = resolve(pathParts, hops: 0)
        let resolvedTree = resolve(splitPath(home.relativePath) + [installTreeFolder], hops: 0)
        guard resolvedTree.count <= resolvedPath.count,
              zip(resolvedTree, resolvedPath).allSatisfy({ comparable($0) == comparable($1) }) else { return }
        throw .insideInstallTree(path: URL(fileURLWithPath: joinPath(lexical(pathParts))), tree: tree)
    }
}
