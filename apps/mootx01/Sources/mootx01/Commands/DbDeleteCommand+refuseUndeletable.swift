// DbDeleteCommand+refuseUndeletable.swift
//
// The catalog refusals `db delete` checks on every platform before owner
// authentication.

import GeniusLocusKit

extension DbDeleteCommand {
    /// Return the registered estate after refusing unknown, default, active and
    /// mounted names, in that order, before owner authentication on every platform.
    /// Only catalog metadata is inspected; the estate's files and keys are untouched.
    static func refuseUndeletable(name: String, catalog: EstateCatalog) throws -> EstateRecord {
        guard let record = catalog.record(named: name) else {
            throw DbRefusal("no estate named '\(name)' is registered. Run `mootx01 db list`.")
        }
        if name == EstateCatalog.defaultName {
            throw DbRefusal("cannot delete 'default' (use uninstall --purge).")
        }
        if catalog.active.name == name {
            throw DbRefusal("'\(name)' is the active estate; run `mootx01 db open <other>` first.")
        }
        if catalog.isMounted(name: name) {
            throw DbRefusal("'\(name)' is mounted; run `mootx01 db unmount \(name)` first.")
        }
        return record
    }
}
