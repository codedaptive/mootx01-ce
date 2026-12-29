// ManagerError+Description.swift
//
// The error in words, as the fatal line prints it.


extension ManagerError: CustomStringConvertible {
    /// The error in words, as the fatal line prints it (the Rust twin's `Display`
    /// gives the same texts).
    public var description: String {
        switch self {
        case .notStarted: return "manager not started"
        case .invalidRetention: return "invalid retention window"
        case .unknownTopologyView: return "unknown topology view"
        }
    }
}
