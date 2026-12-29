import Foundation

extension EstateCatalog {

    static func resolvedExistingPrefix(_ components: [String]) -> (existing: [String], tail: [String]) {
        var count = components.count
        var info = stat()
        while count > 0, stat("/" + components.prefix(count).joined(separator: "/"), &info) != 0 { count -= 1 }
        let prefix = components.prefix(count)
        guard let real = realpath("/" + prefix.joined(separator: "/"), nil) else {
            return (appendLexically([], prefix), Array(components[count...]))
        }
        defer { free(real) }
        return (splitPath(String(cString: real)), Array(components[count...]))
    }
}
