// CommunityCaptureCoordinator+CaptureChoices.swift
// The moot_community_capture_choices endpoint and the default-inbox seeding of an empty estate (CORE-04).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Capture")

extension CommunityCaptureCoordinator {

    // MARK: - Endpoint: moot_community_capture_choices

    /// Return available capture destinations and the default policy.
    ///
    /// Destinations are derived from the CURRENT canonical estate state:
    /// all non-tombstoned rooms across all wings, ordered alphabetically by
    /// destination id ("wing/room"). Each room → one CaptureDestination.
    ///
    /// The defaultPolicy is private-leaning (CORE-04: never silently widen):
    ///   - destinationID: first destination (alphabetical by id)
    ///   - sensitivity: .restricted
    ///   - exportEligible: false
    ///   - lanEligible: false
    ///
    /// EMPTY-ESTATE SEEDING
    /// ────────────────────
    /// When the estate has no rooms, this method seeds the private default capture
    /// inbox ("personal/capture") before building the destinations list. Seeding is
    /// done here, not in estate_create, because this seam also covers pre-existing
    /// empty estates (raw LocusKit opens, migrations). Seeding is idempotent:
    /// subsequent calls find the room in GLK `listRooms(in:)` and skip the write path.
    ///
    /// If estate access or inbox seeding fails, returns an empty destinations
    /// array and a sentinel defaultPolicy with destinationID="" rather than
    /// propagating the error to callers.
    ///
    /// - Parameter now: The caller's instant used to file the seeded inbox drawer;
    ///   supplied by the daemon's dispatch edge.
    public func captureChoices(now: Date) async -> JSONValue {
        let destinations: [CaptureDestination]
        do {
            let handle = try await requireHandle()
            var rooms = try await host.kit.listRooms(in: handle)

            // If the estate has no rooms, seed the default capture inbox
            // ("personal/capture") so a valid default destination exists.
            //
            // WHY HERE: this is the only seam that covers both fresh estates and
            // pre-existing empty estates (raw LocusKit opens). The estate_create
            // path would miss the latter.
            //
            // WHY IDEMPOTENT: once the sentinel drawer exists, GLK listRooms(in:)
            // returns "personal/capture" and the `rooms.isEmpty` guard is false, so
            // later calls take the read-only path. The room persists across restarts.
            if rooms.isEmpty {
                try await seedDefaultCaptureInbox(kit: host.kit, handle: handle, now: now)
                // Re-read rooms so the newly-created room appears in the list.
                rooms = try await host.kit.listRooms(in: handle)
                log.info("capture_choices: seeded default inbox — estate now has \(rooms.count, privacy: .public) room(s)")
            }

            destinations = rooms
                .map { room in destinationFrom(wing: room.wing, room: room.name) }
                .sorted { $0.id < $1.id }
        } catch {
            log.error("capture_choices: estate access failed: \(error, privacy: .public)")
            // Fail open on choices — return empty destinations rather than an error.
            // The capture endpoint will fail closed if called.
            destinations = []
        }

        // Sensitivities: all four contract-defined levels, in escalating order.
        let sensitivities: [CaptureSensitivity] = [.normal, .elevated, .restricted, .secret]

        let defaultDestID = destinations.first?.id ?? ""
        let defaultPolicy = CaptureDefaultPolicy(
            destinationID: defaultDestID,
            sensitivity: .restricted,
            exportEligible: false,
            lanEligible: false
        )

        return CaptureChoices(
            destinations: destinations,
            sensitivities: sensitivities,
            defaultPolicy: defaultPolicy
        ).toJSONValue()
    }

    // MARK: - Default inbox seeding

    /// Seed the private default capture inbox into a brand-new (empty) estate.
    ///
    /// Called by `captureChoices(now:)` when GLK `listRooms(in:)` returns empty.
    /// Captures a single system-initialization sentinel drawer into the
    /// "personal/capture" wing/room. LocusKit's capture path creates wing
    /// and room nodes on demand (EstateVerbs.captureBatch's createNode calls),
    /// so no explicit node-creation step is needed.
    ///
    /// The sentinel drawer is:
    ///   - wing: "personal"  (normalized: "personal")
    ///   - room: "capture"   (normalized: "capture")
    ///   - sensitivity: .restricted  (private-leaning; matches defaultPolicy)
    ///   - exportability: .private_  (non-exportable; private-leaning)
    ///   - channel: .actuator        (MCP-agent-driven origin)
    ///
    /// This is NOT a user-visible note — it is an implementation artifact that
    /// establishes the room so GLK `listRooms(in:)` has something to enumerate.
    /// The sentinel content marks it as system-origin so diagnostic tools
    /// can distinguish it from user captures.
    ///
    /// Errors propagate to the caller (`captureChoices`), which logs them and
    /// falls back to the empty-destinations path (fail-open for the choices
    /// endpoint).
    ///
    /// - Parameter now: The caller's instant used to file the seeded inbox drawer;
    ///   supplied by the daemon's dispatch edge through `captureChoices(now:)`.
    private func seedDefaultCaptureInbox(kit: GeniusLocusKit, handle: EstateHandle, now: Date) async throws {
        // The sentinel frame uses the same defaults as a private user capture:
        //   - UDC 007 = "Media. Books. Recreation" — the general capture anchor
        //     used throughout CommunityCaptureCoordinator for user captures.
        //   - embeddingModelID matches the capture coordinator's standard value
        //     so future indexing passes treat the sentinel like any other drawer.
        //   - addedBy is prefixed "system:" to distinguish it from user captures
        //     in audit logs and diagnostic scans.
        let frame = CaptureFrame(
            content: "system: default capture inbox — initialized by moot_community_capture_choices",
            channel: .actuator,
            room: "capture",
            latticeAnchor: .udc("007"),
            addedBy: "system:capture_choices",
            embeddingModelID: "community-capture-v1",
            sensitivity: .restricted,
            exportability: .private_,
            wing: "personal"
        )
        _ = try await kit.capture(handle, frame, now: now)
    }
}
