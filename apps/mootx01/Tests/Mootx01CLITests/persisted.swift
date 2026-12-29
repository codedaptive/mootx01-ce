// persisted.swift
//
// The on-disk catalog read shared by the db create key-order suite and the db
// delete authentication suite.

#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// The catalog as persisted on disk under the scratch configuration directory.
func persisted() throws -> EstateCatalog { try EstateCatalog.load() }
#endif
