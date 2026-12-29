// MultiEstateMountSetTests.swift

#if os(macOS)
import Testing
@testable import mootx01

/// `ServeMounts.names` decides which estates a `mootx01 serve` mounts beside the one
/// it serves. It is a pure function of plain values, so these tests need no catalog
/// and no override: they are not nested in `DrainClosesEstateTests` (this target's serial parent).
///
/// Inputs, in order:
///   activeName         the install catalog's active (index zero) estate
///   recordedMounted    the catalog's stored mounted names; the active one may be included
///   servedName         the estate this serve opens
///   servesActiveOnDisk true when the served estate is the install catalog's active
///                      estate on disk: `--db` absent, or a name or path that selects the
///                      active estate, and not `--in-memory`; a `--db` that selects another
///                      estate, by name or path, is false
///   http               the resident transport is HTTP
///   frozen             the frozen posture is on (`--frozen` or `MOOTX01_FROZEN=1`)
///   flagged            the registered names the `--mount` values resolved to, in argv
///                      order (`ServeMounts.plan` resolves them; `MultiEstateMountPlanTests`)
///
/// Output: the names to mount, in order, with no duplicates and without the served name.
struct MultiEstateMountSetTests {

    /// An ordinary `mootx01 serve --http` of the active estate, with nothing mounted
    /// and nothing flagged. Each test overrides only the inputs it is about.
    private static func names(
        active: String = "default",
        recorded: [String] = [],
        served: String = "default",
        onDisk: Bool = true,
        http: Bool = true,
        frozen: Bool = false,
        flagged: [String] = []
    ) -> [String] {
        ServeMounts.names(
            activeName: active,
            recordedMounted: recorded,
            servedName: served,
            servesActiveOnDisk: onDisk,
            http: http,
            frozen: frozen,
            flagged: flagged)
    }

    @Test("recorded mounts apply to an ordinary HTTP serve of the active estate, the active one left out")
    func recordedMountsApply() {
        #expect(Self.names(recorded: ["default", "alpha", "beta"]) == ["alpha", "beta"])
    }

    @Test("a recorded list that already leaves out the active estate gives the same set")
    func recordedMountsMayOmitActive() {
        #expect(Self.names(recorded: ["alpha", "beta"]) == ["alpha", "beta"])
    }

    @Test("flagged names follow the recorded mounts")
    func flaggedNamesFollowRecorded() {
        #expect(Self.names(recorded: ["alpha"], flagged: ["gamma"]) == ["alpha", "gamma"])
    }

    @Test("duplicates are dropped, keeping the first occurrence")
    func duplicatesKeepFirstOccurrence() {
        #expect(Self.names(recorded: ["alpha", "beta"], flagged: ["beta", "gamma", "gamma", "alpha"])
                == ["alpha", "beta", "gamma"])
    }

    @Test("the served estate's name is dropped from the set, flagged or recorded")
    func servedNameIsDropped() {
        #expect(Self.names(recorded: ["alpha"], flagged: ["default", "beta"]) == ["alpha", "beta"])
        #expect(Self.names(recorded: ["beta"], served: "alpha", onDisk: false, flagged: ["alpha", "gamma"])
                == ["gamma"])
    }

    @Test("a stdio serve mounts nothing; recorded mounts are ignored silently")
    func stdioServeMountsNothing() {
        #expect(Self.names(recorded: ["alpha"], http: false, flagged: ["beta"]) == [])
    }

    @Test("a frozen serve mounts nothing, even over HTTP")
    func frozenServeMountsNothing() {
        #expect(Self.names(recorded: ["alpha"], frozen: true, flagged: ["beta"]) == [])
    }

    @Test("a serve not on the active estate on disk applies no recorded mounts")
    func notOnDiskAppliesNoRecorded() {
        #expect(Self.names(recorded: ["alpha"], served: "scratch", onDisk: false) == [])
    }

    @Test("a --db path still mounts the flagged names")
    func dbPathStillAppliesFlagged() {
        #expect(Self.names(recorded: ["alpha"], served: "scratch", onDisk: false, flagged: ["beta"]) == ["beta"])
    }

    @Test("--in-memory over HTTP mounts the flagged names and not the recorded ones")
    func inMemoryKeepsFlagged() {
        #expect(Self.names(recorded: ["alpha"], onDisk: false, flagged: ["beta"]) == ["beta"])
    }

    @Test("with a foreign --db served, the active estate is mounted when flagged")
    func foreignDBServeKeepsActiveWhenFlagged() {
        #expect(Self.names(served: "scratch", onDisk: false, flagged: ["default"]) == ["default"])
    }

    @Test("the active estate alone in the recorded list mounts nothing")
    func activeAloneMountsNothing() {
        #expect(Self.names(recorded: ["default"]) == [])
    }

    @Test("nothing recorded and nothing flagged mounts nothing")
    func nothingMountsNothing() {
        #expect(Self.names() == [])
    }
}

#endif
