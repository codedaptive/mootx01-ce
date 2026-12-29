import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

extension ToolDispatcher {
    /// A parsed `view_range` argument.
    enum MemoryViewRange: Equatable, Sendable {
        /// No usable range: the whole file is shown.
        case wholeFile
        /// A two-element range with an element that is not an integer.
        case refused
        /// A 1-based start and an end, where end -1 means end of file.
        case range(Int64, Int64)
    }

    /// Parses `view_range`. A string is split on "," keeping empty parts and
    /// each part trimmed; an array is taken as is. Two parts that are both
    /// 64-bit integers (JSON integers only, so `1.0` is not one) give a range;
    /// two parts where either is not refuse; any other count, and any other
    /// JSON type, show the whole file.
    static func parseViewRange(_ value: JSONValue?) -> MemoryViewRange {
        switch value {
        case .string(let text):
            let parts = text.split(separator: ",", omittingEmptySubsequences: false)
                .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
            guard parts.count == 2 else { return .wholeFile }
            guard let start = Int64(parts[0]), let end = Int64(parts[1]) else { return .refused }
            return .range(start, end)
        case .array(let elements):
            guard elements.count == 2 else { return .wholeFile }
            guard case .integer(let start) = elements[0], case .integer(let end) = elements[1] else {
                return .refused
            }
            return .range(start, end)
        default:
            return .wholeFile
        }
    }
}
