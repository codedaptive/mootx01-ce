extension DrawerStore {
    static func undecodableVerdict(skipped: Int, first: Result<Drawer, any Error>?) throws -> Bool? {
        if skipped > 0 { return true }
        switch first {
        case nil:
            return nil
        case .success:
            return false
        case .failure(LocusKitError.corruptStoredValue):
            return true
        case .failure(let error):
            throw error
        }
    }
}
