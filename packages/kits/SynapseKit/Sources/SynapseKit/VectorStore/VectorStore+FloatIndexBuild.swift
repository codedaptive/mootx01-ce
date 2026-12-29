// VectorStore+FloatIndexBuild.swift
// The admission-gated build of a per-model float index.

import OSLog
import PersistenceKit

extension VectorStore {

    /// Attempt to build the FloatBruteForceIndex for `modelID` and cache it in
    /// `floatIndices`, subject to a charge on `residentMemoryLedger`, the one
    /// cap shared by every store in the process (PERSISTENCEKIT_SPEC I-22a).
    ///
    /// The check MUST happen before `_fetchFloatRecords` materialises every payload
    /// into memory — checking after the fetch would allocate the very spike this
    /// admission gate exists to prevent. The gate therefore:
    ///   1. Counts rows via RowStore.count (no payload transferred).
    ///   2. Derives stride from the `dim` column of one sampled row.
    ///   3. Projects the total heap cost.
    ///   4. Reserves the projection on the ledger under (`residentLedgerOwner`,
    ///      `modelID`). A refusal increments `floatIndexAdmissionRefusalCount`,
    ///      logs, and returns `nil`; nothing is charged.
    ///   5. Only if admitted: fetches the full record set, builds the index,
    ///      caches it in `floatIndices`, seeds `liveFloatCounts`, and returns it.
    ///      A build that ends without caching (nil or thrown) credits its charge
    ///      back to the ledger on the way out.
    ///
    /// Callers that receive `nil` MUST fall through to the table-scan path so the
    /// query returns correct results — a refusal is a cache miss, not an error.
    ///
    /// - Returns: the built and cached `FloatBruteForceIndex`, or `nil` when:
    ///   (a) no float rows exist for the model (caller's scan returns empty),
    ///   (b) the sampled row carries no readable `dim`, so no projection can be made,
    ///   (c) the ledger refused the projected charge, or
    ///   (d) the rows vanished between the count and the full fetch (a race
    ///       with a delete),
    ///   (e) a `publishShadowGeneration` flip was open during the build, so
    ///       the serving generation it read may not have committed, or
    ///   (f) a serving float write or a drop of the model's float lane landed
    ///       between the table read and the install (SPEC B-13h install
    ///       guard), so the index may miss a written row or hold a deleted
    ///       one; nothing is installed and the charge is released, or
    ///   (g) the cached serving selection moved from the generation fetched.
    func _buildFloatIndexIfAdmitted(modelID: String) async throws -> FloatBruteForceIndex? {
        try await _observeCommittedChangesWithAddresses()
        let epoch = registryFlipEpoch
        // Stamped before the first read, as a rebuild or load does (B-13h).
        let stamp = _hnswMembershipStamp(for: modelID)
        let servingGen = try await _servingGeneration(for: modelID)

        // Step 1: count rows without materialising payloads.
        let rowCount = try await storage.rowStore.count(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "kind"),
                    .int(Int64(VectorKind.float32.rawValue))),
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(servingGen))
            ])
        )
        guard rowCount > 0 else {
            // No float rows for this model: the scan path will return empty results.
            return nil
        }

        // Step 2: project four bytes per float32 from the sampled row's `dim`.
        // A malformed payload is skipped at fetch, not a reason to reject the model.
        let sampleRows = try await storage.rowStore.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "kind"),
                    .int(Int64(VectorKind.float32.rawValue))),
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(servingGen))
            ]),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let sampleRow = sampleRows.first,
              case let .int(dim)? = sampleRow["dim"],
              dim >= 0, dim <= Int64(UInt32.max) else {
            // Cannot determine stride; fall back to the scan path conservatively.
            return nil
        }
        let stride = Int(dim) * 4

        // Step 3: project byte cost.
        let projection = _projectFloatIndexBytes(recordCount: rowCount, stride: stride)

        // Step 4: charge the shared ledger. Re-reserving a key replaces its
        // charge, so a concurrent build of the same model is counted once.
        guard residentMemoryLedger.reserve(
            owner: residentLedgerOwner, key: modelID, bytes: projection
        ) else {
            floatIndexAdmissionRefusalCount += 1
            log.warning(
                "VectorStore: float-index admission refused modelID=\(modelID, privacy: .public) projection=\(projection) residentTotal=\(self.residentMemoryLedger.reservedBytes) ceiling=\(self.residentMemoryLedger.ceilingBytes.map { String($0) } ?? "none", privacy: .public) — falling back to table-scan"
            )
            return nil
        }
        floatIndexFootprints[modelID] = projection
        // The charge is held across the awaits below with no entry in
        // floatIndices yet; the in-flight count keeps the release pass from
        // crediting it back. On the way out, a build that did not cache an
        // index releases its charge unless another build of the model is
        // still running.
        floatIndexBuildsInFlight[modelID, default: 0] += 1
        defer {
            let remaining = (floatIndexBuildsInFlight[modelID] ?? 1) - 1
            floatIndexBuildsInFlight[modelID] = remaining > 0 ? remaining : nil
            _releaseDroppedFloatIndexCharges()
        }

        // Step 5: admitted — fetch full records, build, cache.
        let records = try await _fetchFloatRecords(modelID: modelID, generation: servingGen)
        guard let arr = Self.buildFloatArray(from: records) else {
            // Records vanished between count and fetch (race with deletion).
            // Return nil so caller uses the scan; scan will return empty.
            return nil
        }
        let index = FloatBruteForceIndex()
        await index.build(from: arr)
        try await _runHNSWInstallInterleave(at: .exactBuild)
        // A flip that opened or closed during the build may have shown it an
        // uncommitted serving generation. Such an index is not cached; the
        // caller answers from the table scan instead.
        guard _registryReadIsCommitted(since: epoch) else { return nil }
        // A serving float write or a float-lane drop that landed during the
        // awaits above changed rows this index was built from: it may miss a
        // written row or still hold a deleted one. Such an index is not
        // cached; the defer releases its charge and the caller answers from
        // the table scan (SPEC B-13h install guard).
        guard _hnswMembershipUnchanged(since: stamp, for: modelID) else { return nil }
        guard (servingGenerations[modelID] ?? servingGen) == servingGen else { return nil }
        // Seed the live count so the HNSW threshold check is accurate from the
        // very first query on this partition.
        liveFloatCounts[modelID] = UInt32(records.count)
        // A concurrent build of the same model may have cached its index
        // during the awaits above; this one replaces it under the same charge.
        floatIndices[modelID] = index
        floatIndexGenerations[modelID] = servingGen
        return index
    }
}
