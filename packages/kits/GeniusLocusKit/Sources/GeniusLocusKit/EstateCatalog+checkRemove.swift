// EstateCatalog+checkRemove.swift
//
// Checking whether a registered estate can be removed from the catalog.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

extension EstateCatalog {

    /// Check whether `remove(name:)` would refuse this name, without saving or
    /// changing anything. A caller that destroys an estate's files or keys
    /// calls this first, so it refuses before any destruction. A failure to
    /// save the catalog is not something this can foresee.
    ///
    /// Throws exactly the refusal `remove(name:)` throws, in this order:
    /// - `unknownName` when no registered record has the name.
    /// - `cannotRemoveActive` when that registered record is at the head. A
    ///   transient record of the same name at the head does not count.
    /// - `cannotRemoveLastRegistered` when it is the only registered record,
    ///   whatever transient record is at the head.
    public func checkRemove(name: String) throws {
        _ = try removablePosition(named: name)
    }
}
