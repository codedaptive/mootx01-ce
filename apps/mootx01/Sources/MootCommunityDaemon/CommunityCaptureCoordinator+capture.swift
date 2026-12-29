// CommunityCaptureCoordinator+capture.swift
// One function of 240 lines, kept whole under the small-files conversion's no-logic-change rule.
// The moot_community_capture endpoint: validate, persist and return the outcome (CORE-04).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Capture")

extension CommunityCaptureCoordinator {

    // MARK: - Endpoint: moot_community_capture

    /// Validate arguments, persist the capture record, and return the outcome.
    ///
    /// CORE-04 validation order (checked in sequence, stopping at the first refusal):
    ///   1. content must not be empty.
    ///   2. destinationID must exist in the current estate state.
    ///   3. lanEligible=true with exportEligible=false → privacy-escalation refusal.
    ///   4. sensitivity "secret" with exportEligible=true → privacy-escalation refusal.
    ///   5. sensitivity "secret" with lanEligible=true  → privacy-escalation refusal.
    ///
    /// Idempotency: if requestID is already in the ledger AND the payload matches,
    /// the original receipt is returned without writing a new record. If the payload
    /// DIFFERS from the original, request-conflict is returned.
    ///
    /// Persistence: a successful capture writes a Drawer in the destination room
    /// and updates the durable ledger file.
    ///
    /// - Parameters:
    ///   - arguments: The capture request to validate and persist.
    ///   - now: The caller's instant used to file the drawer; supplied by the
    ///     daemon's dispatch edge.
    public func capture(arguments: CaptureArguments, now: Date) async -> JSONValue {
        let requestKey = arguments.requestID.uuidString.lowercased()

        // ── Idempotency check ────────────────────────────────────────────────
        // The ledger deliberately contains policy metadata only. Exact-retry
        // comparison reads the canonical content from the encrypted estate;
        // no content-derived oracle is persisted in this plaintext sidecar.
        let ledger: [String: LedgerEntry]
        do {
            ledger = try readLedger()
        } catch {
            log.error("capture: ledger migration failed closed: \(error, privacy: .public)")
            return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
        if let existing = ledger[requestKey] {
            guard let recordID = UUID(uuidString: existing.recordID),
                  let sensitivity = CaptureSensitivity(rawValue: existing.sensitivity) else {
                log.error("capture: corrupt ledger entry for requestID \(requestKey, privacy: .public)")
                return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
            }

            do {
                let handle = try await requireHandle()
                guard let storedDrawer = try await host.kit.allDrawers(in: handle)
                    .first(where: { $0.id == existing.recordID }) else {
                    log.error("capture: ledger record missing from estate for requestID \(requestKey, privacy: .public)")
                    return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
                }
                guard existingMatchesArguments(existing, drawer: storedDrawer, arguments: arguments) else {
                    return CaptureOutcome.refused(
                        field: .destination,
                        reason: "request-conflict"
                    ).toJSONValue()
                }

                let rooms = try await host.kit.listRooms(in: handle)
                let destination = destinations(from: rooms)
                    .first(where: { $0.id == existing.destinationID })
                    ?? destinationFromID(existing.destinationID)
                let policy = CapturePolicy(
                    destination: destination,
                    sensitivity: sensitivity,
                    exportEligible: existing.exportEligible,
                    lanEligible: existing.lanEligible
                )
                return CaptureOutcome.applied(recordID: recordID, effectivePolicy: policy).toJSONValue()
            } catch {
                log.error("capture: exact-retry verification failed: \(error, privacy: .public)")
                return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
            }
        }

        // ── Validation ───────────────────────────────────────────────────────

        // 1. content must not be empty.
        guard !arguments.content.isEmpty else {
            return CaptureOutcome.refused(
                field: .content,
                reason: "capture-content-invalid"
            ).toJSONValue()
        }

        // 2. destination must exist in the current estate.
        let allDestinations: [CaptureDestination]
        let handle: EstateHandle
        do {
            handle = try await requireHandle()
            let rooms = try await host.kit.listRooms(in: handle)
            allDestinations = destinations(from: rooms)
        } catch {
            log.error("capture: estate access failed: \(error, privacy: .public)")
            return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        guard let resolvedDestination = allDestinations.first(where: { $0.id == arguments.destinationID }) else {
            // Unresolved destination: an empty id is destination-forbidden, any other
            // id is destination-stale. Nothing records previously known destinations,
            // so stale and forbidden are classified by id shape alone.
            let reason = arguments.destinationID.isEmpty ? "destination-forbidden" : "destination-stale"
            return CaptureOutcome.refused(field: .destination, reason: reason).toJSONValue()
        }

        // 3. lanEligible=true requires exportEligible=true (contract invariant).
        //    LAN eligibility implies the record can leave the local machine via the
        //    LAN sync channel, which is a superset of export eligibility. A record
        //    that cannot be exported cannot be LAN-synced either.
        if arguments.lanEligible && !arguments.exportEligible {
            return CaptureOutcome.refused(
                field: .lanEligibility,
                reason: "privacy-escalation"
            ).toJSONValue()
        }

        // 4. Secret sensitivity prevents export — export would widen privacy.
        if arguments.sensitivity == .secret && arguments.exportEligible {
            return CaptureOutcome.refused(
                field: .exportEligibility,
                reason: "privacy-escalation"
            ).toJSONValue()
        }

        // 5. Secret sensitivity prevents LAN sync — same reasoning as export.
        if arguments.sensitivity == .secret && arguments.lanEligible {
            return CaptureOutcome.refused(
                field: .lanEligibility,
                reason: "privacy-escalation"
            ).toJSONValue()
        }

        // ── Ledger-miss recovery───────────────────────────────────────
        //
        // The crash window: GLK capture succeeds but writeLedger() never
        // runs (process killed, power loss). On retry the ledger has no entry
        // for this requestID, so the idempotency check above already missed.
        //
        // Recovery: before writing a new drawer we query the estate for a
        // drawer stamped with the versioned request binding under
        // "moot_community_capture/{requestKey}/v2/".
        // If found, the previous attempt committed to the estate; we rebuild
        // the ledger entry and return the original receipt without re-capturing.
        //
        // This works because addedBy encodes the requestKey (see CaptureFrame
        // construction below — "moot_community_capture/{requestKey}"). The
        // requestKey is the deterministic lowercase UUID string of requestID,
        // so the query is both stable and unique.
        let addedByPrefix = "moot_community_capture/\(requestKey)"
        let addedByMarker = recoveryMarker(requestKey: requestKey, arguments: arguments)
        do {
            let allDrawers = try await host.kit.allDrawers(in: handle)
            if let recovered = allDrawers.first(where: {
                $0.addedBy == addedByPrefix || $0.addedBy.hasPrefix(addedByPrefix + "/v2/")
            }) {
                guard recovered.addedBy == addedByMarker,
                      recovered.content == arguments.content,
                      (recovered.subject ?? "") == arguments.subject,
                      recovered.adjectiveSensitivity == arguments.sensitivity.adjectiveSensitivity,
                      recovered.exportability == (arguments.exportEligible ? .public_ : .private_)
                else {
                    return CaptureOutcome.refused(
                        field: .destination,
                        reason: "request-conflict"
                    ).toJSONValue()
                }
                // The previous attempt committed to the estate. Rebuild the ledger
                // entry so future retries take the fast path, then return the receipt.
                let recoveredEntry = LedgerEntry(
                    recordID: recovered.id,
                    destinationID: arguments.destinationID,
                    sensitivity: arguments.sensitivity.rawValue,
                    exportEligible: arguments.exportEligible,
                    lanEligible: arguments.lanEligible
                )
                var updatedLedger = ledger
                updatedLedger[requestKey] = recoveredEntry
                do {
                    try writeLedger(updatedLedger)
                } catch {
                    log.error("capture: recovered ledger write failed: \(error, privacy: .public)")
                    return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
                }
                let recoveredRecordID = UUID(uuidString: recovered.id) ?? UUID()
                let policy = CapturePolicy(
                    destination: resolvedDestination,
                    sensitivity: arguments.sensitivity,
                    exportEligible: arguments.exportEligible,
                    lanEligible: arguments.lanEligible
                )
                log.info("capture: recovered from ledger-miss, requestID=\(requestKey, privacy: .public) recordID=\(recovered.id, privacy: .public)")
                return CaptureOutcome.applied(recordID: recoveredRecordID, effectivePolicy: policy).toJSONValue()
            }
        } catch {
            // Recovery query failed — proceed with normal capture. If the estate
            // already has the drawer we will write a duplicate, but that is
            // preferable to returning an error for what might be a first attempt.
            log.warning("capture: ledger-miss recovery query failed: \(error, privacy: .public) — proceeding with capture")
        }

        // ── Persist capture record ───────────────────────────────────────────

        let (wing, room) = parseDestinationID(arguments.destinationID)

        // The subject is stored as the LocusKit subject field (progressive recall).
        // exportEligible maps to AdjectiveExportability; lanEligible has no frame
        // field and is carried by the ledger entry and the recovery marker.
        //
        // addedBy encodes the requestKey so a subsequent ledger-miss recovery
        // can locate this drawer through GLK's handle-scoped allDrawers verb.
        let frame = CaptureFrame(
            content: arguments.content,
            channel: .actuator,   // MCP-driven capture uses the actuator channel
            room: room,
            latticeAnchor: .udc("007"),  // UDC 007 = "Media. Books. Recreation" — general capture
            addedBy: addedByMarker,      // versioned request binding for exact ledger-miss recovery
            embeddingModelID: "community-capture-v1",
            sensitivity: arguments.sensitivity.adjectiveSensitivity,
            exportability: arguments.exportEligible ? .public_ : .private_,
            wing: wing,
            subject: arguments.subject.isEmpty ? nil : arguments.subject
        )

        let drawer: Drawer
        do {
            // ORDERING: GLK capture commits BEFORE writeLedger().
            // A crash between these two calls is survivable via ledger-miss
            // recovery (the addedByMarker query above finds the drawer on retry).
            drawer = try await host.kit.capture(handle, frame, now: now)
        } catch {
            log.error("capture: drawer write failed: \(error, privacy: .public)")
            return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        let recordID = UUID(uuidString: drawer.id) ?? UUID()

        // ── Write ledger entry ────────────────────────────────────────────────

        let policy = CapturePolicy(
            destination: resolvedDestination,
            sensitivity: arguments.sensitivity,
            exportEligible: arguments.exportEligible,
            lanEligible: arguments.lanEligible
        )
        let entry = LedgerEntry(
            recordID: drawer.id,
            destinationID: arguments.destinationID,
            sensitivity: arguments.sensitivity.rawValue,
            exportEligible: arguments.exportEligible,
            lanEligible: arguments.lanEligible
        )
        var updatedLedger = ledger
        updatedLedger[requestKey] = entry
        do {
            try writeLedger(updatedLedger)
        } catch {
            log.error("capture: ledger write failed after estate commit: \(error, privacy: .public)")
            return CaptureOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.debug("capture: applied requestID=\(requestKey, privacy: .public) recordID=\(drawer.id, privacy: .public)")
        return CaptureOutcome.applied(recordID: recordID, effectivePolicy: policy).toJSONValue()
    }
}
