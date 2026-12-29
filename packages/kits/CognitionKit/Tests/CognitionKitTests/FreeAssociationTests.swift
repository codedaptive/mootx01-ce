import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes
@testable import CognitionKit
import CognitionKitTestSupport

/// Free association — structure lens (category 1). Spreads activation from
/// a seed drawer over a wing's drawer-to-drawer tunnel graph (a restart
/// random walk, NeuronKit spreadingActivation) and returns the top-k
/// most-activated memories. Read-only; "what this memory reminds me of."
/// Swift peer of run_free_association.
@Suite("FreeAssociationTests")
struct FreeAssociationTests {

    private static let wing = "study"

    // Long deterministic walk so visit frequencies are stable to assert on.
    private static let walkLength = 20_000

    // CK-FA-1: associations surface the reachable graph, ranked by proximity —
    // direct neighbour outranks the two-hop memory, the seed is excluded, and
    // a disconnected component never surfaces.
    @Test("associates reachable, excludes unreachable")
    func associatesReachableExcludesUnreachable() async throws {
        let handle = makeTestHandle()
        // S ↔ A ↔ C is disconnected from D ↔ E.
        let tunnels = makeTestTunnels([("S", "A"), ("A", "S"), ("A", "C"), ("C", "A"), ("D", "E"), ("E", "D")], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let assoc = try await FreeAssociationLens.run(
            reads: fake, handle: handle, wing: Self.wing,
            seedDrawerID: "S", walkLength: Self.walkLength, k: 10)

        let ids = assoc.map(\.drawerID)
        #expect(ids.contains("A"), "the directly-tunneled memory surfaces")
        #expect(ids.contains("C"), "the two-hop memory surfaces, weaker")
        #expect(!ids.contains("S"), "the seed is not its own association")
        #expect(!ids.contains("D") && !ids.contains("E"),
                "the disconnected component never surfaces")

        let a = assoc.first { $0.drawerID == "A" }?.activation ?? 0
        let c = assoc.first { $0.drawerID == "C" }?.activation ?? 0
        #expect(a > c, "direct neighbor outranks the two-hop memory")
    }

    // CK-FA-2: a seed absent from the graph yields no associations.
    @Test("seed absent from graph is empty")
    func seedAbsentFromGraphIsEmpty() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([("A", "B")], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })
        let assoc = try await FreeAssociationLens.run(
            reads: fake, handle: handle, wing: Self.wing,
            seedDrawerID: "S", walkLength: Self.walkLength, k: 10)
        #expect(assoc.isEmpty)
    }

    // CK-FA-4 (p2 ruling R-FP-SEED): one request walks identically in both
    // ports. The tunnel ids are uppercase UUIDs, the spelling Swift writes;
    // ARIA passes the seed lowercase in both ports. The recipe matches the
    // seed and the endpoints up to letter case and seeds the walk with FNV-1a
    // of the seed text as given. Pinned to one literal here and in Rust
    // `ck_fa4_a_lowercase_seed_walks_the_pinned_path`.
    @Test("a lowercase seed walks the pinned path over uppercase ids")
    func lowercaseSeedWalksThePinnedPath() async throws {
        let s = "5EED0000-0000-4000-8000-00000000000A", a = "A0000000-0000-4000-8000-00000000000A"
        let b = "B0000000-0000-4000-8000-00000000000B", c = "C0000000-0000-4000-8000-00000000000C"
        let handle = makeTestHandle()
        // Filing instants are one second apart to preserve walk adjacency order.
        let tunnels = makeTestTunnels([(s, a), (a, s), (a, b), (b, c), (c, s), (s, c)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let seed = s.lowercased()
        #expect(FNV.hash64(seed) == FreeAssociationPin.seedHash)
        let walked = try await FreeAssociationLens.run(
            reads: fake, handle: handle, wing: Self.wing, seedDrawerID: seed, walkLength: 2_000, k: 10)
            .map { "\($0.drawerID)=\($0.activation)" }
        #expect(walked == FreeAssociationPin.walk)
        // The stored spelling as given also finds the seed (another walk seed).
        let upper = try await FreeAssociationLens.run(
            reads: fake, handle: handle, wing: Self.wing, seedDrawerID: s, walkLength: 2_000, k: 10)
        #expect(Set(upper.map(\.drawerID)) == [a, b, c])
    }
}

/// The CK-FA-4 pin, shared literally with the Rust twin.
enum FreeAssociationPin {
    static let seedHash: UInt64 = 3_891_872_656_029_073_409
    static let walk: [String] = [
        "C0000000-0000-4000-8000-00000000000C=0.2555",
        "A0000000-0000-4000-8000-00000000000A=0.203",
        "B0000000-0000-4000-8000-00000000000B=0.085",
    ]
}
