// TableExistsWrapperFixtures.swift
// TableExistsWrapperTests setup: the forwarding wrappers its audit case runs over.

import PersistenceKit
import PersistenceKitTestSupport

/// The forwarding wrappers in PersistenceKitTestSupport.
enum AuditForwardingWrapper: String, CaseIterable, Sendable {
    case blockHandleOnly, faulting

    func wrap(_ inner: any Storage) -> any Storage {
        switch self {
        case .blockHandleOnly: BlockHandleOnlyStorage(wrapping: inner)
        case .faulting: FaultingStorage(wrapping: inner, cell: FaultCell(table: "none"))
        }
    }
}
