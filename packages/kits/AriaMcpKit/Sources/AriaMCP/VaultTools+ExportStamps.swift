// VaultTools+ExportStamps.swift
//
// The per-note stamps `moot_vault_export` hands to VaultKit's manifest
// merge (`VaultExportManifest.merge`).

import Foundation
import VaultKit

extension VaultTools {

    /// SHA-256 the export-written notes and return their manifest stamps,
    /// keyed by vault-relative path.
    ///
    /// `writtenPaths` is the export's receipt (`ExportReport.notePaths`) —
    /// the only notes whose disk content is known to agree with the estate's
    /// record at this instant. Hashing is restricted to that set: stamping a
    /// note the export did not write (foreign, scope-excluded, or user-edited
    /// and not re-exported) would certify agreement nobody verified, and a
    /// note so mis-certified matches the manifest on the next reconcile and
    /// is never surfaced again. Un-stamped notes fall into reconcile's
    /// "added" bucket — changed/needs-review, fail toward surfacing.
    ///
    /// The hash is over the file's raw bytes (`sha256Hex(_:)`), not a decoded
    /// string: reconcile compares these stamps with `hashAllNotes`, which
    /// hashes bytes, and a text round trip can change them (a UTF-8 BOM, for
    /// one), which would report an untouched note as modified.
    ///
    /// The stamps carry no drawer id (`drawerID: nil`): this layer knows the
    /// path the export wrote, not which drawer it came from.
    static func exportStamps(
        vaultURL: URL, writtenPaths: [String]
    ) throws -> [String: VaultExportManifestEntry] {
        var stamps: [String: VaultExportManifestEntry] = [:]
        for rel in Set(writtenPaths) {
            try requireContainedStampPath(rel)
            let url = vaultURL.appendingPathComponent(rel)
            // Regular-file gate: the read follows symlinks, so a note swapped
            // for a symlink between fromIR's write and this hash (TOCTOU)
            // would stamp the hash of any file this process can read.
            // `.isSymbolicLinkKey` detects both live and broken symlinks. A
            // non-regular entry is skipped, not stamped — no certification,
            // so the path surfaces as changed / needs review on the next
            // reconcile. Fail toward surfacing.
            guard let rv = try? url.resourceValues(
                    forKeys: [.isRegularFileKey, .isSymbolicLinkKey]),
                  rv.isSymbolicLink != true, rv.isRegularFile == true else { continue }
            // The export just wrote this path through fromIR's containment
            // guards; the direct read hashes the actual disk bytes so the
            // stamp certifies exactly what landed.
            let data = try Data(contentsOf: url)
            stamps[rel] = VaultExportManifestEntry(sha256: sha256Hex(data), drawerID: nil)
        }
        return stamps
    }

    /// Refuse a stamp path that could leave the vault root.
    ///
    /// fromIR throws on traversal before an export reaches the stamp, but
    /// that is containment by call ordering, not by construction. Enforcing
    /// it here too means a caller with un-vetted paths cannot turn the stamp
    /// read into an arbitrary-file hash oracle. Same lexical rules as the
    /// fromIR write guard: no "..", no ".", no absolute prefix, no backslash,
    /// no empty components. Decided per scalar: a "/" or "\" followed by a
    /// combining mark is still a separator to the filesystem, so it is
    /// refused too.
    private static func requireContainedStampPath(_ rel: String) throws {
        let scalars = rel.unicodeScalars
        let components = scalars.split(separator: "/", omittingEmptySubsequences: false)
        guard scalars.first != "/", !scalars.contains("\\"),
              components.allSatisfy({ c in
                  !c.isEmpty
                      && !c.elementsEqual("..".unicodeScalars)
                      && !c.elementsEqual(".".unicodeScalars)
              }) else {
            throw VaultKitError.adapterError(
                "manifest stamp path escapes the vault root; stamp refused")
        }
    }
}
