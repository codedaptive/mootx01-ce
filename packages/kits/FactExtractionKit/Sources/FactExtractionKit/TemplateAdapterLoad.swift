public enum TemplateAdapterLoad: Sendable, Equatable {
    case loaded
    case notInstalled
    case refused(reason: String)
}
