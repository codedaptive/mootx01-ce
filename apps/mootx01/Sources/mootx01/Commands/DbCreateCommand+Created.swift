// DbCreateCommand+Created.swift
//
// The value `DbCreateCommand.performCreate` returns: the estate record it made
// and whether the catalog registered it.

import GeniusLocusKit

extension DbCreateCommand {
    /// What `performCreate` made.
    struct Created {
        let record: EstateRecord
        let registered: Bool
    }
}
