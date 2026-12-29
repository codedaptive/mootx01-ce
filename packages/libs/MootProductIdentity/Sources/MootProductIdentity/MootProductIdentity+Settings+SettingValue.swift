extension MootProductIdentity.Settings {
    public enum SettingValue: Sendable, Equatable {
        case string(String)
        case bool(Bool)

        var jsonObject: Any {
            switch self {
            case .string(let text): text
            case .bool(let flag): flag
            }
        }
    }
}
