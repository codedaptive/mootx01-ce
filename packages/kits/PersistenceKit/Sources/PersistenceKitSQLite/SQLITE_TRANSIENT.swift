// SQLITE_TRANSIENT.swift
//
// The SQLITE_TRANSIENT destructor constant for sqlite3 binds.

import SQLCipher

// SQLITE_TRANSIENT tells sqlite to copy the data before returning.
let SQLITE_TRANSIENT = unsafeBitCast(OpaquePointer(bitPattern: -1), to: sqlite3_destructor_type.self)
