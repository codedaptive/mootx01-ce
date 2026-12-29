// TopologyLevel.swift: which v4 topology level a `GET /api/graph` request asks for.

/// A v4 level of `GET /api/graph?level=`: the estate's wings, one wing's rooms,
/// or one room's chest groups, drawers and edges.
enum TopologyLevel: Sendable, Equatable {
    case wings
    case wing(focus: String)
    case room(focus: String)

    /// Why a `level`/`focus` pair is refused; `rawValue` is the 400 body's `error`.
    enum Refusal: String, Error, Equatable {
        case unknownLevel = "unknown topology level"
        case focusRequired = "topology focus required"
    }

    /// Read the `level` and `focus` query values.
    ///
    /// - Returns: nil for the full graph payload (`level` absent or `full`).
    /// - Throws: `unknownLevel` for any other level, `estate`, `community`,
    ///   `local` and the empty value included; `focusRequired` for `wing` or
    ///   `room` with `focus` absent or empty.
    static func parse(level: String?, focus: String?) throws(Refusal) -> TopologyLevel? {
        switch level {
        case nil, "full": return nil
        case "wings": return .wings
        case "wing", "room":
            guard let focus, !focus.isEmpty else { throw .focusRequired }
            return level == "wing" ? .wing(focus: focus) : .room(focus: focus)
        default: throw .unknownLevel
        }
    }

    /// The level's name on the wire (`"level"`).
    var name: String {
        switch self {
        case .wings: "wings"
        case .wing: "wing"
        case .room: "room"
        }
    }

    /// The focused container id; nil on `wings`.
    var focus: String? {
        switch self {
        case .wings: nil
        case .wing(let focus), .room(let focus): focus
        }
    }
}
