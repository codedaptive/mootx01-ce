// rowCryptoProtectedColumns.swift

import Foundation

/// The protected columns for `table`, or an empty list when the table has
/// none. The match is exact — no prefix rule, no wildcard, no default — so
/// a new content-bearing table joins the protected set only by being added
/// to the map deliberately.
package func rowCryptoProtectedColumns(for table: String) -> [String] {
    rowCryptoProtectedColumnsByTable[table] ?? []
}
