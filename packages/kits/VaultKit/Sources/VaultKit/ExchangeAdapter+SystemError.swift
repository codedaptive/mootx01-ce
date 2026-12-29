import Foundation

extension ExchangeAdapter {
    /// The `POSIXError` for `code` (by default the current `errno`), or `EIO`
    /// when the code has no `POSIXErrorCode` case.
    static func systemError(_ code: Int32 = errno) -> POSIXError {
        POSIXError(POSIXErrorCode(rawValue: code) ?? .EIO)
    }
}
