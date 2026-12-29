// sqliteConnectionLog.swift
//
// The module's shared connection logger.

import MootProductIdentity
import OSLog

let sqliteConnectionLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitSQLite.Connection")
