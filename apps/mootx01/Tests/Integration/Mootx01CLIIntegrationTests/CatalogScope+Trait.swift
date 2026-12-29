// CatalogScope+Trait.swift
//
// `.catalogScope`, the trait spelling of `CatalogScope`.

import Testing

extension Trait where Self == CatalogScope {
    /// Each test case runs against its own temporary install catalog.
    static var catalogScope: Self { CatalogScope() }
}
