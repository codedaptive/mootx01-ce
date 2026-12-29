import FactExtractionKit
import Foundation

/// The package member a case names, inside the unpacked copy. A path that
/// is absolute or climbs out, and a member that is not a regular file (its own
/// type, links not followed, so a link in the archive cannot lead out of the
/// copy) or does not resolve under the copy, are refused, never followed.
func packageMember(_ member: String, in unpacked: URL, case number: Int) throws -> URL {
    let refusal = FactExtractionError.invalidRequest("case \(number) names a member that is not a regular file in its package: \(member)")
    guard !member.hasPrefix("/"), !member.split(separator: "/").contains("..") else { throw refusal }
    let file = unpacked.appendingPathComponent(member)
    guard let type = try? FileManager.default.attributesOfItem(atPath: file.path)[.type] as? FileAttributeType,
          type == .typeRegular,
          file.resolvingSymlinksInPath().path.hasPrefix(unpacked.resolvingSymlinksInPath().path + "/") else { throw refusal }
    return file
}
