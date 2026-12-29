extension MatrixRecordError: CustomStringConvertible {
    public var description: String {
        switch self {
        case .corrupt(let detail): "corrupt matrix record: \(detail)"
        case .workingSetLimit(let detail): "matrix working set limit: \(detail)"
        case .publicationConflict: "matrix publication conflict"
        case .sourceChanged: "matrix source changed"
        case .maintenanceUnavailable: "matrix maintenance unavailable"
        }
    }
}
