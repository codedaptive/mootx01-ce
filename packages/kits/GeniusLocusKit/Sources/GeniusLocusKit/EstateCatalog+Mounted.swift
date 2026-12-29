// EstateCatalog+Mounted.swift
//
// The mounted estates: the list, mount and unmount.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// The mounted estates by name: the default (index zero) first, always,
    /// then the stored list in mount order without the default. A catalog
    /// with no stored list mounts the default alone.
    public var mounted: [String] {
        let defaultName = records[0].name
        return [defaultName] + mountedNames.filter { $0 != defaultName }
    }

    /// Whether the estate with this name is mounted. The default always is.
    public func isMounted(name: String) -> Bool {
        records[0].name == name || mountedNames.contains(name)
    }

    /// Mount a registered estate beside the default and save. Mounting an
    /// estate that is already mounted, the default included, changes nothing
    /// in the list. A transient or unregistered name is refused with
    /// `unknownName`: only the file's estates can be mounted.
    public mutating func mount(name: String) throws {
        try requireRegistered(name)
        if !isMounted(name: name) { mountedNames.append(name) }
        try save()
    }

    /// Unmount an estate and save. The default (index zero) is refused with
    /// `cannotUnmountDefault`; an unregistered name with `unknownName`; a
    /// registered estate that is not mounted changes nothing in the list.
    public mutating func unmount(name: String) throws {
        guard records[0].name != name else { throw EstateCatalogError.cannotUnmountDefault(name) }
        try requireRegistered(name)
        mountedNames.removeAll { $0 == name }
        try save()
    }

    /// Throws `unknownName` unless a registered record carries this name. A
    /// transient record of the same name does not count.
    private func requireRegistered(_ name: String) throws {
        guard registeredPosition(named: name) != nil else {
            throw EstateCatalogError.unknownName(name)
        }
    }
}
