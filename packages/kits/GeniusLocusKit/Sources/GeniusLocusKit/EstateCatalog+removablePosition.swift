// EstateCatalog+removablePosition.swift
//
// Finding the registered record a removal deletes, or why it is refused.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

extension EstateCatalog {

    /// The index of the registered record `remove(name:)` deletes, or the
    /// refusal `checkRemove(name:)` lists. The one implementation of both.
    func removablePosition(named name: String) throws -> Int {
        guard let index = registeredPosition(named: name) else {
            throw EstateCatalogError.unknownName(name)
        }
        guard index != 0 else { throw EstateCatalogError.cannotRemoveActive(name) }
        guard records.contains(where: { $0.kind == .registered && $0.name != name }) else {
            throw EstateCatalogError.cannotRemoveLastRegistered(name)
        }
        return index
    }
}
