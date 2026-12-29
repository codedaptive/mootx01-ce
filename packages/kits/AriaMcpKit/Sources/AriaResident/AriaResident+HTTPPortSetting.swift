extension AriaResident {
    /// The result of reading MOOTX01_HTTP_PORT.
    public enum HTTPPortSetting: Equatable, Sendable {
        case unset
        case port(UInt16)
        case refused(HTTPPortRefusal)
    }
}
