import Foundation

extension EstateCatalog {

    @_spi(Testing) @TaskLocal
    public static var scopedInstallTreeHome: URL?

    static var installTreeHome: URL? {
        if let scoped = scopedInstallTreeHome { return scoped }
        let environment = ProcessInfo.processInfo.environment
        return pickInstallTreeHome(
            environmentHome: environment["HOME"],
            sandboxed: environment["APP_SANDBOX_CONTAINER_ID"] != nil,
            platformHome: getpwuid(getuid())?.pointee.pw_dir.map { String(cString: $0) })
    }
}
