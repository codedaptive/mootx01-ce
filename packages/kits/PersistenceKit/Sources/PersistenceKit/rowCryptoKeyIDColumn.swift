// rowCryptoKeyIDColumn.swift

import Foundation

/// The column carrying a row's key identifier. Present on every table that
/// declares protected columns; absent elsewhere, which is precisely why the
/// seam must not stamp it onto an unprotected table.
package let rowCryptoKeyIDColumn = "keyID"
