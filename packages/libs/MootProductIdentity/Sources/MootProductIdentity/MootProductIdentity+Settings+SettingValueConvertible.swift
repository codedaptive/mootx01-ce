extension MootProductIdentity.Settings {
    public protocol SettingValueConvertible: Sendable {
        var settingValue: SettingValue { get }
    }
}
