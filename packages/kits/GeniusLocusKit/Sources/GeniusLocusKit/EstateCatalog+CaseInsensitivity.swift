// EstateCatalog+CaseInsensitivity.swift
//
// Whether a directory looks names up case-insensitively.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// A file's device and inode numbers: two paths with equal identities name
    /// the same file.
    struct FileIdentity: Equatable {
        let device: UInt64
        let inode: UInt64
    }

    /// Whether names in `directoryPath` itself are looked up
    /// case-insensitively, asked of that directory rather than assumed from
    /// the platform or from another directory: its listing and the identity
    /// of each spelling (`attributesOfItem`, which does not traverse a final
    /// link) go to `caseInsensitivity(listing:identity:)`. An unreadable
    /// directory answers no. Only the directory the absent tail would be
    /// created in is asked, never a parent: a parent on the same device can
    /// follow another rule (Linux ext4 sets case folding per directory). The
    /// same probe as Rust's `names_are_case_insensitive`.
    static func namesAreCaseInsensitive(in directoryPath: String) -> Bool {
        let fileManager = FileManager.default
        guard let listing = try? fileManager.contentsOfDirectory(atPath: directoryPath) else { return false }
        return caseInsensitivity(listing: listing) { name in
            guard let attributes = try? fileManager.attributesOfItem(atPath: (directoryPath as NSString).appendingPathComponent(name)),
                  let device = (attributes[.systemNumber] as? NSNumber)?.uint64Value,
                  let inode = (attributes[.systemFileNumber] as? NSNumber)?.uint64Value else { return nil }
            return FileIdentity(device: device, inode: inode)
        }
    }

    /// The case decision for one directory, from its complete `listing` and
    /// an `identity` lookup of a name in it. The first listed name holding an
    /// ASCII letter is swapped in the case of its ASCII letters. When the
    /// listing also holds the swapped spelling, the directory keeps two
    /// entries that differ only in case, so it is case-sensitive, even if the
    /// two are hard links to one file. Otherwise the directory is
    /// case-insensitive exactly when the swapped spelling, absent from the
    /// listing, still looks up the same file as the listed one. A directory
    /// listing no such name gives no answer, and no answer is no: the tail
    /// then compares exactly, which can miss a registered record (a deleted
    /// estate in an empty folder) but never selects one for a different
    /// directory. ASCII only, because a volume's folding of other scripts
    /// (`ß`, `İ`) differs from Unicode lowercasing and would make the probe
    /// itself unreliable.
    static func caseInsensitivity(listing: [String], identity: (String) -> FileIdentity?) -> Bool {
        func isASCIILetter(_ byte: UInt8) -> Bool { (0x41...0x5A).contains(byte) || (0x61...0x7A).contains(byte) }
        guard let name = listing.first(where: { $0.utf8.contains(where: isASCIILetter) }) else { return false }
        // Flipping bit 5 of an ASCII letter swaps its case; UTF-8 stays valid.
        let swapped = String(decoding: name.utf8.map { isASCIILetter($0) ? $0 ^ 0x20 : $0 }, as: UTF8.self)
        guard !listing.contains(swapped),
              let original = identity(name), let variant = identity(swapped) else { return false }
        return original == variant
    }
}
