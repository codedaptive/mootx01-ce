extension Bool: MootProductIdentity.Settings.SettingValueConvertible {
    public var settingValue: MootProductIdentity.Settings.SettingValue { .bool(self) }
}
