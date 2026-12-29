import Foundation

extension EstateCatalog {

    static func resolve(_ components: [String], hops: Int) -> [String] {
        let resolved = resolvedExistingPrefix(components)
        var kept = resolved.existing
        for (index, name) in resolved.tail.enumerated() {
            switch name {
            case ".": continue
            case "..": if !kept.isEmpty { kept.removeLast() }
            default:
                guard hops < linkLimit,
                      let target = try? FileManager.default.destinationOfSymbolicLink(atPath: joinPath(kept + [name])) else {
                    kept.append(name)
                    continue
                }
                let base = target.unicodeScalars.first == "/" ? [] : kept
                return resolve(base + splitPath(target) + resolved.tail.dropFirst(index + 1), hops: hops + 1)
            }
        }
        return kept
    }
}
