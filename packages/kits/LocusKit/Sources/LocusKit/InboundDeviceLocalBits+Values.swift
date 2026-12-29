import Foundation
import PersistenceKit
import SubstrateTypes

extension InboundDeviceLocalBits {
    /// The sent bitmap: nil when none was sent; refused when it is not an int
    /// or bitmap (the error carries the type, never the peer's value).
    static func readable(_ sent: TypedValue?) throws -> Int64? {
        guard let sent else { return nil }
        guard let value = bits(sent) else {
            throw StorageError.typeMismatch(column: "operationalBitmap", expected: .bitmap, actual: sent.typeDescription)
        }
        return value
    }

    /// The derived bitmap written back in the case the peer sent it.
    static func echo(_ values: [String: TypedValue], _ derived: Int64) -> [String: TypedValue] {
        var adjusted = values
        if case .int = values["operationalBitmap"] { adjusted["operationalBitmap"] = .int(derived) }
        else { adjusted["operationalBitmap"] = .bitmap(derived) }
        return adjusted
    }

    static func bits(_ value: TypedValue?) -> Int64? {
        switch value {
        case .bitmap(let bits)?, .int(let bits)?: return bits
        default: return nil
        }
    }
}
