extension EstateEncryptionMigrator {
    /// Daemon control seam. The real implementation is launchd
    /// (`DaemonControl.launchd(homeDirectory:)`); tests inject recorders and
    /// fault throwers so every failure path is drivable without launchd.
    /// The launchd seam lives with the app, which owns LaunchAgent:
    /// `MootInstallerCore` extends this type with `launchd(homeDirectory:)`.
    public struct DaemonControl: Sendable {
        public var isRunning: @Sendable () -> Bool
        public var stop: @Sendable () -> Bool
        public var start: @Sendable () -> Bool

        public init(
            isRunning: @escaping @Sendable () -> Bool,
            stop: @escaping @Sendable () -> Bool,
            start: @escaping @Sendable () -> Bool
        ) {
            self.isRunning = isRunning
            self.stop = stop
            self.start = start
        }

        /// A no-daemon environment (also the test default).
        public static let none = DaemonControl(
            isRunning: { false }, stop: { true }, start: { true })
    }
}
