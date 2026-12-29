// CompiledPostgreSQLPredicate.swift
//
// A compiled PostgreSQL WHERE clause and its positional bindings.

import PersistenceKit

struct CompiledPostgreSQLPredicate {
    let sql: String
    let bindings: [TypedValue]
}
