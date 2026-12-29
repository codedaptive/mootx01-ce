extension String: MootProductIdentity.Settings.SettingValueConvertible {
    public var settingValue: MootProductIdentity.Settings.SettingValue { .string(self) }
}
