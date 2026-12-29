import Foundation

/// The one fixed instant the LocusKitIntegrationTests target passes as `now:`
/// to `DrawerStore(storage:...)`, `DrawerStore.addDrawer`, `Estate.create` and
/// `Estate.open` when a test has no instant of its own. 1_790_000_000 s is 2026-09-21T14:13:20Z: a fixed
/// in-range date, so an open's manifest stamps and clock seed do not depend on
/// when the test runs.
enum TestInstant {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
}
