// MemoryGetTests+TunnelDisclosure.swift: linked tunnels to restricted far endpoints
// and restricted tunnels are withheld from moot_memory_get without a grant.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension MemoryGetTests {

    /// Disclosure gate: tunnel to a restricted far endpoint is withheld when
    /// no grant is active, and appears when a restricted grant is live.
    ///
    /// Three cases, all asserted:
    ///   1. No grant — restricted far endpoint (tunnel born restricted): the tunnel
    ///      is withheld by the own-sensitivity filter in `loadTunnels`
    ///      (adjectiveSensitivity <= ceiling).
    ///      DrawerStore.addTunnel stamps the tunnel with the maximum sensitivity of
    ///      its endpoints at creation time (`DrawerStore.stampedTunnel`), so a tunnel
    ///      to a .restricted drawer is itself .restricted and never reaches the
    ///      far-endpoint check in `loadTunnels`.
    ///   2. Restricted grant — same setup as case 1: the tunnel appears with far_endpoint_id.
    ///   3. Normal-sensitivity tunnel, far endpoint upgraded to .restricted after link:
    ///      the tunnel's own sensitivity stays .normal (stamped at creation when both
    ///      endpoints were .normal), so it passes the own-sensitivity filter. The
    ///      far-endpoint check in `loadTunnels` then drops it because the far endpoint
    ///      is now above the default ceiling.
    ///
    /// Gate discipline: `#require` on the source drawer row ensures assertions
    /// run even when the tunnels array is empty — zero assertions would not
    /// prove anything.
    @Test func tunnelDisclosureGatesRestrictedFarEndpoint() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-tunnel-disclosure")
        let handle = try await openEstate(in: kit, owner: owner)
        let source = try await seed("source for disclosure gate", room: "mg-disclosure", in: handle, kit: kit)
        // Far endpoint is restricted — above the default elevated ceiling.
        let restricted = try await seed("restricted far endpoint", room: "mg-disclosure",
            sensitivity: .restricted, in: handle, kit: kit)

        // Build the Case 1/2 fixture through GLK's handle-scoped tunnel verb:
        // moot_link_memories correctly refuses a target above the caller's
        // sensitivity ceiling without a grant, while this fixture needs to
        // preserve the restricted endpoint's filing stamp.
        _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "Agentic Memory", sourceRoom: "mg-disclosure",
            targetWing: "Agentic Memory", targetRoom: "mg-disclosure",
            label: "relates", addedBy: "aria-mcp-tests",
            sourceDrawerId: source.id, targetDrawerId: restricted.id, kind: .references), now: Self.fixtureCaptureInstant)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Case 1 — no grant.
        // DrawerStore.addTunnel stamps the tunnel's own sensitivity as the maximum
        // of its endpoints (.restricted), so the own-sensitivity filter in
        // loadTunnels (adjectiveSensitivity <= ceiling) drops it. The far-endpoint
        // check in loadTunnels is never reached for this fixture.
        // The source drawer IS found (verify with #require so the assertion runs).
        let noGrantResult = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: source.id))
        let sc1 = noGrantResult.objectValue?["structuredContent"]?.objectValue
        let firstMemory1 = try #require(
            sc1?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue,
            "source drawer must be found even with no grant")
        let tunnels1 = firstMemory1["tunnels"]?.arrayValue
        // The restricted far endpoint causes the tunnel to be withheld entirely.
        #expect(tunnels1?.isEmpty == true,
            "tunnel to a restricted far endpoint must be withheld when no grant is active; got: \(String(describing: tunnels1))")

        // Case 2 — restricted grant active.
        // With a grant the ceiling rises to .restricted, the far endpoint becomes
        // visible, and the tunnel appears with its far_endpoint_id.
        let now = Date()
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: now, calendar: .current)

        let grantResult = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: source.id))
        let sc2 = grantResult.objectValue?["structuredContent"]?.objectValue
        let firstMemory2 = try #require(
            sc2?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue,
            "source drawer must be found with a restricted grant")
        let tunnels2 = firstMemory2["tunnels"]?.arrayValue
        let tunnel = try #require(tunnels2?.first?.objectValue,
            "tunnel to the restricted far endpoint must appear under a restricted grant; got: \(String(describing: tunnels2))")
        let farID = tunnel["far_endpoint_id"]?.stringValue
        #expect(farID?.lowercased() == restricted.id.lowercased(),
            "far_endpoint_id must reference the restricted far endpoint under a grant; got: \(String(describing: farID))")

        // Case 3 — normal-sensitivity tunnel, far endpoint upgraded to .restricted
        // after the link was filed.
        //
        // The tunnel is created when both endpoints are .normal, so addTunnel stamps
        // it with .normal sensitivity (adjectiveSensitivity <= ceiling admits it).
        // After the far endpoint is upgraded to .restricted, the far-endpoint check
        // in loadTunnels drops the tunnel because the far drawer is now above the
        // default ceiling (.elevated).
        //
        // This is the only fixture that isolates the far-endpoint check specifically:
        // the tunnel passes the own-sensitivity filter (own sensitivity .normal is
        // within ceiling .elevated) and is then dropped by the far-endpoint check
        // (far endpoint .restricted is above ceiling .elevated).
        let sourceNormal = try await seed("source for line-802 gate", room: "mg-disclosure-802", in: handle, kit: kit)
        let targetNormal = try await seed("initially-normal far endpoint", room: "mg-disclosure-802", in: handle, kit: kit)

        // Both endpoints are .normal when the tunnel is filed — captureTunnel
        // preserves the tunnel's .normal sensitivity stamp (the max of both endpoints).
        _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "Agentic Memory", sourceRoom: "mg-disclosure-802",
            targetWing: "Agentic Memory", targetRoom: "mg-disclosure-802",
            label: "relates", addedBy: "aria-mcp-tests",
            sourceDrawerId: sourceNormal.id, targetDrawerId: targetNormal.id, kind: .references), now: now)

        // Raise the far endpoint through GLK's handle-scoped mutation verb.
        // The correction is a drawer write; no write path re-stamps a references tunnel after
        // creation (the consolidation repair only raises `_consolidated_from` tunnels).
        try await kit.mutate(handle, MutateFrame(
            rowID: targetNormal.id, kind: .correctSensitivity(.restricted)), now: now)

        // Revoke the Case 2 grant before querying — the test must run without
        // a live restricted ceiling, so the far-endpoint check fires rather than
        // the grant lifting the ceiling over .restricted.
        await dispatcher.sensitivityUnlockLedger.lock()

        // Now query without a grant. The tunnel's own sensitivity is .normal
        // (passes the own-sensitivity filter). The far endpoint is .restricted,
        // above the ceiling, so the far-endpoint check drops the tunnel.
        let result802 = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: sourceNormal.id))
        let sc802 = result802.objectValue?["structuredContent"]?.objectValue
        let firstMemory802 = try #require(
            sc802?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue,
            "source drawer must be found (own sensitivity is .normal)")
        let tunnels802 = firstMemory802["tunnels"]?.arrayValue
        #expect(tunnels802?.isEmpty == true,
            "tunnel to an upgraded-.restricted far endpoint must be withheld by line 802; got: \(String(describing: tunnels802))")
    }

    /// The own-sensitivity filter in `loadTunnels` (`adjectiveSensitivity <= ceiling`)
    /// acts independently of the far-endpoint check in `loadTunnels`.
    ///
    /// Fixture: the tunnel's OWN sensitivity is .restricted. The far endpoint
    /// drawer's sensitivity is .normal (within the default .elevated ceiling).
    ///
    /// The far-endpoint check admits this tunnel — the far endpoint IS visible. The
    /// own-sensitivity filter withholds it — the tunnel's own sensitivity .restricted
    /// (raw 32) exceeds the .elevated ceiling (raw 16).
    ///
    /// The tunnel acquires .restricted sensitivity because the source drawer is
    /// .restricted when addTunnel runs. DrawerStore.addTunnel stamps the tunnel
    /// with the maximum sensitivity of its endpoints (.restricted). Correcting the
    /// source drawer to .normal afterward does not change the stored stamp: no write path
    /// re-stamps a references tunnel (the consolidation repair raises only `_consolidated_from`).
    ///
    /// Isolation proof:
    ///   - Bypassing the own-sensitivity filter in `loadTunnels`: the .restricted
    ///     tunnel passes through; the far endpoint .normal is within ceiling, so the
    ///     far-endpoint check does not drop it; tunnel appears in results; this case
    ///     goes RED.
    ///   - Deleting the far-endpoint check instead, leaving the own-sensitivity
    ///     filter intact: the filter still drops the .restricted tunnel; this case
    ///     stays GREEN.
    ///
    /// A case that goes red when EITHER check is removed is not isolating the
    /// rule. This case goes red ONLY when the own-sensitivity filter is removed.
    ///
    /// Room-level variant (nil far endpoint): cannot be expressed through the
    /// public MCP API. moot_link_memories always requires two drawer IDs.
    /// A nil-targetDrawerId tunnel is architecturally possible in the schema but
    /// has no creation path in the ARIA v2 tool catalog.
    @Test func tunnelOwnSensitivityGateIsolateLine780() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-line780-isolation")
        let handle = try await openEstate(in: kit, owner: owner)

        // Source starts .restricted so addTunnel stamps the tunnel with
        // .restricted sensitivity (max of .restricted source and .normal target).
        let source = try await seed("source for line-780 isolation",
            room: "mg-line780",
            sensitivity: .restricted,
            in: handle, kit: kit)
        // Far endpoint is .normal — within the default .elevated ceiling.
        let farEndpoint = try await seed("normal far endpoint for line-780 isolation",
            room: "mg-line780",
            in: handle, kit: kit)

        // Build the fixture through GLK's handle-scoped tunnel verb. The tunnel
        // is stamped .restricted (max of source .restricted and farEndpoint
        // .normal) because both endpoints retain their filing sensitivity when
        // captured.
        _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "Agentic Memory", sourceRoom: "mg-line780",
            targetWing: "Agentic Memory", targetRoom: "mg-line780",
            label: "relates", addedBy: "aria-mcp-tests",
            sourceDrawerId: source.id, targetDrawerId: farEndpoint.id, kind: .references), now: Self.fixtureCaptureInstant)

        // Correct the source drawer through GLK's handle-scoped mutation verb.
        // The correction is a drawer write; no write path re-stamps a references tunnel after
        // creation (the consolidation repair only raises `_consolidated_from` tunnels).
        try await kit.mutate(handle, MutateFrame(
            rowID: source.id, kind: .correctSensitivity(.normal)), now: Self.fixtureCaptureInstant)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Query without a grant (ceiling .elevated).
        // Source drawer: .normal, within ceiling — appears in get results.
        // Tunnel own sensitivity: .restricted, exceeds ceiling — dropped by the
        // own-sensitivity filter in loadTunnels (adjectiveSensitivity <= ceiling).
        // The far-endpoint check is never reached for this tunnel.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: source.id))
        let sc = result.objectValue?["structuredContent"]?.objectValue
        let firstMemory = try #require(
            sc?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue,
            "source drawer must be found after sensitivity correction to .normal")
        let tunnels = firstMemory["tunnels"]?.arrayValue
        // The own-sensitivity filter in loadTunnels (adjectiveSensitivity <= ceiling)
        // withholds this tunnel. The far endpoint is .normal and would survive the
        // far-endpoint check, so this result isolates the own-sensitivity filter.
        #expect(tunnels?.isEmpty == true,
            "tunnel with own sensitivity .restricted must be withheld by the tunnel-own-sensitivity gate (adjectiveSensitivity <= ceiling) even when the far endpoint is .normal; got: \(String(describing: tunnels))")
    }
}
