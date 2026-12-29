import Darwin
import Foundation

/// Whether the link `name` in `parent` names a real folder inside the vault,
/// decided from the link's own target and never by opening through it.
///
/// The target is read with `readVaultLinkTarget`; an unreadable, empty,
/// over-long or non-UTF-8 target is not inside. The target is split at every `/`
/// scalar (`vaultPathFields`) into vault-relative names (empty components and
/// `.` are skipped):
/// - A relative target starts from `parentNames`, the vault-relative names of
///   `parent`. A `..` before any of the target's own names drops one name; a
///   `..` above the root, or after one of the target's names (which could
///   cross another link), is not inside.
/// - An absolute target must start with the vault's standardized path or, failing
///   that, its `realpath`; the rest are the names, and a `..` there is not inside.
///
/// Those names are opened from `root` one by one with `openVaultComponent`;
/// each must be a folder. A link (a chain is never followed), a file, another
/// kind of entry or a failed open is not inside. No names (the vault root
/// itself) is inside.
func folderLinkStaysInside(
    _ name: String, in parent: VaultFolderHandle, parentNames: [String], root: VaultFolderHandle, vaultURL: URL
) -> Bool {
    guard let target = readVaultLinkTarget(name, in: parent),
          let names = target.unicodeScalars.first == "/"
            ? absoluteNames(target, vaultURL: vaultURL) : relativeNames(target, from: parentNames)
    else { return false }
    var current = root
    for name in names {
        guard case .folder(let next)? = try? openVaultComponent(name, in: current, as: .folder) else { return false }
        current = next
    }
    return true
}

private func relativeNames(_ target: String, from parentNames: [String]) -> [String]? {
    var names = parentNames
    var pushed = false
    for part in vaultPathFields(target).filter({ !$0.isEmpty }) where part != "." {
        guard part == ".." else {
            names.append(part)
            pushed = true
            continue
        }
        guard !pushed, names.popLast() != nil else { return nil }
    }
    return names
}

private func absoluteNames(_ target: String, vaultURL: URL) -> [String]? {
    let parts = vaultPathFields(target).filter { !$0.isEmpty }
    let prefixes = [vaultURL.standardizedFileURL.path] + (resolvedPath(vaultURL.path).map { [$0] } ?? [])
    for prefix in prefixes {
        let head = vaultPathFields(prefix).filter { !$0.isEmpty }
        guard parts.starts(with: head) else { continue }
        let rest = parts.dropFirst(head.count).filter { $0 != "." }
        return rest.contains("..") ? nil : rest
    }
    return nil
}

private func resolvedPath(_ path: String) -> String? {
    guard let resolved = realpath(path, nil) else { return nil }
    defer { free(resolved) }
    return String(cString: resolved)
}
