public enum TemplateAdapterPick: Sendable, Equatable {
    case base
    case measured
    case assigned(AdapterAssignmentCause)
}
