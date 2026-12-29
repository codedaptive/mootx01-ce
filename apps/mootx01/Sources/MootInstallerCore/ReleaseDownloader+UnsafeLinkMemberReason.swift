import Foundation

extension ReleaseDownloader {

    static func unsafeLinkMemberReason(names: [String], longLines: [String]) -> String? {
        guard names.count == longLines.count else {
            return "tar -tf and tar -tvf listings differ in length (\(names.count) names, \(longLines.count) lines)"
        }
        var links = Set<[[UInt8]]>()
        for (name, line) in zip(names, longLines) {
            switch line.unicodeScalars.first {
            case "h"?:
                return "hard link member: \(name.debugDescription)"
            case "l"?:
                guard line.components(separatedBy: " -> ").count == 2 else {
                    return "symlink listing does not have exactly one ' -> ': \(name.debugDescription)"
                }
                links.insert(normalisedLinkPath(name))
            case "-"?, "d"?:
                continue
            default:
                return "member is not a file, directory or symlink: \(name.debugDescription)"
            }
        }
        for name in names {
            let parts = normalisedLinkPath(name)
            if (1..<max(parts.count, 1)).contains(where: { links.contains(Array(parts.prefix($0))) }) {
                return "member lies under a symlink member: \(name.debugDescription)"
            }
        }
        return nil
    }

    private static func normalisedLinkPath(_ name: String) -> [[UInt8]] {
        name.utf8
            .split(separator: UInt8(ascii: "/"))
            .filter { !$0.elementsEqual(".".utf8) }
            .map { part in part.map { (UInt8(ascii: "A")...UInt8(ascii: "Z")).contains($0) ? $0 + 32 : $0 } }
    }
}
