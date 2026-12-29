// TableTFixtures.swift
// The table `t`: HasNoTables, TableExists and SchemaLedgerVersion suites declare it.

import PersistenceKit

/// `t(id text pk, n integer)`.
let tableT = TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])
