extension UninstallCommand {
    static func noClientsStop(wiredCount: Int, chosenCount: Int, purge: Bool, target: String?) -> String? {
        if target == nil, wiredCount == 0 {
            return purge ? nil : "Nothing to uninstall — no wired clients found."
        }
        return chosenCount == 0 ? "No clients selected." : nil
    }
}
