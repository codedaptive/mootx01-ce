// EstateCatalog+record.swift
//
// Record lookups by name, by directory and by `--db <value>`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// The first record with this name, of either kind, or nil when none has
    /// it. After `open(selecting:)` a transient record at the head is returned
    /// before a registered record of the same name.
    public func record(named name: String) -> EstateRecord? {
        records.first { $0.name == name }
    }

    /// The index of the registered record carrying this name, or nil when none
    /// does. A transient record of the same name (at the head after
    /// `open(selecting:)`) never counts. Every mutator and the `--db` selector
    /// look names up through this.
    func registeredPosition(named name: String) -> Int? {
        records.firstIndex { $0.kind == .registered && $0.name == name }
    }

    /// The registered record whose directory is `directory`, compared by
    /// canonical path (`canonicalDirectory(of:)`, `sameDirectory`): each path
    /// is standardised, its longest existing prefix resolved (symbolic links,
    /// the on-disk case) and the absent rest compared as typed, or with ASCII
    /// case folded where that prefix's directory looks names up
    /// case-insensitively. So a
    /// registered estate reached through a linked volume, an alias or another
    /// letter case resolves to its record even when its directory does not
    /// exist. Transient records are never matched. Nil when no registered
    /// record lives there.
    public func record(atDirectory directory: URL) -> EstateRecord? {
        let wanted = Self.canonicalDirectory(of: directory)
        return records.first {
            $0.kind == .registered && Self.sameDirectory(Self.canonicalDirectory(of: $0.directory), wanted)
        }
    }

    /// The registered record a `--db <value>` names, or nil when the value
    /// names none: a bare name is looked up by name among registered records
    /// only; a pathname is looked up by the canonical path of `path/name/`.
    /// Throws only for a value that is not a valid selector. Does not select and does not attach: this is
    /// the question "is that a registered estate?", which `open(selecting:)`
    /// asks before any transient attach and a guard may ask on its own.
    public func registeredRecord(selecting value: String) throws -> EstateRecord? {
        let selector = try EstateSelector(value)
        guard let directory = selector.directory else {
            return registeredPosition(named: selector.name).map { records[$0] }
        }
        return record(atDirectory: directory)
    }
}
