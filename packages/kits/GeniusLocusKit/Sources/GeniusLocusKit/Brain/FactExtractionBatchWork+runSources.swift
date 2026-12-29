// Over 150 lines: runSources() is one function; splitting its body would be a logic change.
import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension FactExtractionBatchWork {
    /// Records a staged result whose discard failed, for the next run's
    /// retry. Best effort: a record that cannot be written leaves the row as
    /// a failed discard always did, and never changes the attempt's outcome.
    private func recordUndiscarded(_ resultID: String) async {
        _ = try? await checkpoints.compareAndSwap(id: Self.undiscardedJobID(resultID), stream: Self.undiscardedStream,
            expected: nil, payload: Data(resultID.utf8),
            stamp: HLC(physicalTime: EpochMillis.from(now), logicalCount: 0, nodeID: 0))
    }

    /// Whether a peer result this device accepted settles `drawer` here.
    /// All of these must hold:
    /// - this device's acceptance pointer for the source's current work key
    ///   (typed when the host is shaped) names a complete result
    ///   (`completeWithResults` or `completeEmpty`);
    /// - that result's provider recipe id is this device's active recipe, so
    ///   bit 28 keeps meaning "settled under the active recipe";
    /// - the pointer's rank is at least the rank this device's own publication
    ///   would carry (`FactDerivationAdapter.localPublicationRank`), so a
    ///   rank-0 baseline receiver profile never settles a source.
    /// A pointer that fails to read (a corrupt or mismatched pointer) never
    /// settles: the source stays owed and the duty extracts it.
    private func peerResultSettles(_ drawer: Drawer) async -> Bool {
        let work = extractor is any ShapedFactExtractor
            ? FactDerivationAdapter.typedWorkKey(estateID: estateID, source: drawer)
            : FactDerivationAdapter.workKey(estateID: estateID, source: drawer)
        guard let accepted = try? await derivations.acceptedWithQualityRank(workKey: work) else { return false }
        return (accepted.result.outcome == .completeWithResults || accepted.result.outcome == .completeEmpty)
            && accepted.result.providerRecipeID == recipeID
            && accepted.qualityRank >= Int64(FactDerivationAdapter.localPublicationRank)
    }

    func runSources() async throws -> FactExtractionBatchResult {
        var completed = 0, filed = 0, rejected = 0, skipped = 0, failed = 0
        var chunks = 0, deferred = 0, inapplicable = 0, rejectedSources = 0, refusedSources = 0
        var advanced = traversedForward
        let instant = now
        for (index, drawer) in drawers.enumerated() {
            try Task.checkCancellation()
            let sequence = Int32(clamping: index)
            let epoch = instant.timeIntervalSince1970
            let epochMillis = EpochMillis.from(instant)
            let upgrade = upgrades[drawer.id]
            let coordination: PreferredWorkerContext?
            if let upgrade {
                coordination = try await revalidateUpgrade(upgrade)
                guard coordination != nil else { deferred += 1; continue }
            } else { coordination = self.coordination }
            // Queue checkpoint IDs are globally unique, even across streams.
            // Keep resumable extraction separate from its upgrade ticket row.
            let id = upgrade.map { GeniusLocusKit.factWorkID("upgrade:" + $0.id) }
                ?? GeniusLocusKit.factWorkID(drawer.id)
            if let upgrade {
                let queue = ProviderUpgradeStore(checkpoints: checkpoints)
                guard try await queue.ticket(id: upgrade.id)?.state == .pending else { skipped += 1; continue }
                if let accepted = try await derivations.accepted(workKey: upgrade.workKey),
                    accepted.packageID == upgrade.targetProfile.packageID,
                    accepted.providerRecipeID == upgrade.targetProfile.providerRecipeID,
                    accepted.qualityProfileID == upgrade.targetProfile.qualityProfileID {
                    try await queue.finish(id: upgrade.id, state: .accepted, now: epochMillis); skipped += 1; continue
                }
            }
            // Peer settle: a source whose peer result this device already
            // accepted is settled here by the duty, not by the receiver, so
            // the receiver's writes never echo. Upgrade tickets are left to
            // the upgrade path above.
            if upgrade == nil, !drawer.areFactsExtracted, await peerResultSettles(drawer) {
                if try await store.markFactExtractionSettled(
                    sourceID: drawer.id, expectedContent: drawer.content, recipeID: recipeID, now: instant) == 1 {
                    advanced = true
                }
                skipped += 1; continue
            }
            let stream = GeniusLocusKit.factWorkStream
            let previous = try await checkpoints.read(id: id, stream: stream)
            let digest = GeniusLocusKit.factSourceDigest(drawer.content)
            var state = try previous.map { try JSONDecoder().decode(FactExtractionProgress.self, from: $0) }
                ?? FactExtractionProgress(sourceID: drawer.id, sourceDigest: digest,
                    recipeID: recipeID, contentKind: drawer.contentKind.rawValue,
                    maximumCharacters: extractor.spec.maximumInputCharacters)
            if state.version != 1 { throw FactExtractionError.invalidRequest("unsupported fact checkpoint version") }
            if state.sourceDigest != digest || state.recipeID != recipeID
                || state.contentKind != drawer.contentKind.rawValue
                || state.outcome == .completed || state.outcome == .completedEmpty {
                state.restart(.newWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: false)
            }
            let typedHost = extractor is any ShapedFactExtractor
            if typedHost && state.typed == nil {
                state.restart(.newWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: true)
            } else if !typedHost && state.typed != nil {
                state.restart(.newWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: false)
            }
            // A checkpoint whose exclusions cite chunk qualifications the
            // current qualifier would not file, or that are not accepted here
            // as negatives, restarts: its fact result could not cite them.
            if let typed = state.typed, !typed.qualifiedExcludedShapes.isEmpty {
                var current = false
                if let qualifier, let qualificationPolicy {
                    let base = FactQualificationDerivation.workKey(estateID: estateID, source: drawer,
                        qualifier: qualifier, policy: qualificationPolicy, languageHint: languageHint)
                    current = try await FactQualificationDerivation.checkpointExclusionsCurrent(base: base,
                        typed: typed, derivations: derivations)
                }
                if !current {
                    state.restart(.sameWork, drawer: drawer, digest: digest, recipeID: recipeID,
                        maximumCharacters: extractor.spec.maximumInputCharacters, typed: true)
                }
            }
            // A typed checkpoint staged under another template library (a
            // re-exported selector package) would fail the storage guard at
            // publish, which requires the payload's library,
            // on every pass. It restarts at byte zero under the active library.
            // Settled checkpoints are left alone.
            if let typed = state.typed, !state.outcome.isTerminal,
               typed.candidates.contains(where: { item in
                   item.canonicalValue.templatePayload.map { $0.libraryDigest != extractor.templateLibrary?.digest } ?? false }) {
                state.restart(.sameWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: true)
            }
            if (state.partialPasses ?? 0) >= 2 { deferred += 1; continue }
            if let upgrade, state.outcome.isTerminal || state.outcome == .filteredNegative {
                try await ProviderUpgradeStore(checkpoints: checkpoints).finish(id: upgrade.id, state: .rejected, now: epochMillis)
                deferred += 1; continue
            }
            if state.outcome == .filteredNegative {
                if let qualifier, let qualificationPolicy {
                    let work = FactQualificationDerivation.workKey(estateID: estateID, source: drawer,
                        qualifier: qualifier, policy: qualificationPolicy, languageHint: languageHint)
                    if try await derivations.accepted(workKey: work)?.outcome == .filteredNegative {
                        deferred += 1; continue
                    }
                }
                state.restart(.sameWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: typedHost)
            }
            // Inference that spans runs (a source wider than one model window,
            // a staged checkpoint carried into a later run, or a typed
            // partial-pass retry that keeps its candidates) is pinned to the
            // access policy it began under. A run that reads another access
            // half or provenance, or finds output held with no pin (written
            // before the pin existed), restarts inference at byte zero, so no
            // fact inferred under one policy is published under another. The
            // partial-pass bound, the refusal count, the backoff, the lease
            // and the first-owed time carry over, so the restart neither
            // re-infers early, takes another worker's lease nor re-queues the
            // source as newly owed.
            let sourceAccess = drawer.adjectiveBitmap & ~FactDerivationAdapter.stateFieldMask
            if state.holdsInferenceOutput, !state.outcome.isTerminal,
               state.sourceAccess != sourceAccess || state.sourceProvenance != drawer.provenance {
                state.restart(.sameWork, drawer: drawer, digest: digest, recipeID: recipeID,
                    maximumCharacters: extractor.spec.maximumInputCharacters, typed: typedHost)
                state.reason = FactPublicationRefusal.reason
            }
            if !state.holdsInferenceOutput {
                state.sourceAccess = sourceAccess; state.sourceProvenance = drawer.provenance
            }
            if state.outcome.isTerminal || state.nextAttemptAt > epoch || state.leaseUntil > epoch {
                // A rejected checkpoint whose mark was never written (a process
                // that died between the checkpoint and the mark) is settled now,
                // so it leaves the debt instead of being re-read by every batch.
                // Idempotent: 0 when the bit is already set.
                if upgrade == nil && state.outcome == .rejected && !drawer.areFactsExtracted {
                    if try await store.markFactExtractionRejected(
                        sourceID: drawer.id, expectedContent: drawer.content, recipeID: recipeID, now: instant) == 1 {
                        advanced = true
                    }
                }
                deferred += 1; continue
            }
            if let coordination {
                let workerNow = epochMillis
                state.coordinationFirstOwedAt = state.coordinationFirstOwedAt ?? upgrade?.firstOwedAt ?? workerNow
                let work = typedHost ? FactDerivationAdapter.typedWorkKey(estateID: estateID, source: drawer)
                    : FactDerivationAdapter.workKey(estateID: estateID, source: drawer)
                let shapes = Set(typedHost ? FactShapeCatalog.shapes.map(\.id) : [FactDerivationAdapter.shapeID])
                let choice = try await coordination.admit(work: work, shapeIDs: shapes,
                    firstOwedAt: state.coordinationFirstOwedAt!, now: workerNow,
                    packageID: "\(extractor.spec.modelID)@\(extractor.spec.modelVersion)", recipeID: recipeID, executionRequest: executionRequest)
                guard choice.execution == .local else {
                    state.reason = choice.reason
                    _ = try await checkpoints.compareAndSwap(id: id, stream: stream,
                        expected: previous, payload: try JSONEncoder().encode(state),
                        stamp: HLC(physicalTime: workerNow, logicalCount: sequence, nodeID: 0))
                    deferred += 1; continue
                }
            }
            let admission = await resourceEligibility()
            guard admission.runnable else {
                state.reason = admission.reason
                _ = try await checkpoints.compareAndSwap(id: id, stream: stream, expected: previous,
                    payload: JSONEncoder().encode(state), stamp: HLC(physicalTime: epochMillis, logicalCount: sequence, nodeID: 0))
                deferred += 1; continue
            }
            state.leaseToken = UUID().uuidString.lowercased()
            state.leaseUntil = epoch + Double(sourceLeaseSeconds)
            let stamp = HLC(physicalTime: epochMillis, logicalCount: sequence, nodeID: 0)
            let claim = try JSONEncoder().encode(state)
            guard try await checkpoints.compareAndSwap(id: id, stream: stream,
                expected: previous, payload: claim, stamp: stamp) else { skipped += 1; continue }
            var filedThisSource = 0
            var resourceWaitReason: String?
            do {
                // These are structural records, not prose. Code/JSON and mixed
                // content remain eligible; no model failure implies ineligibility.
                if drawer.contentKind == .fingerprintOnly || drawer.contentKind == .dataset
                    || drawer.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                    state.outcome = .notApplicable
                    state.reason = "eligibility-v1: structural handle or no textual content"
                    inapplicable += 1
                } else if !state.readyToPublish {
                    guard let chunk = FactSourceChunker.next(originalSource: drawer.content,
                        start: state.nextStart, startUTF8Byte: state.nextStartUTF8Byte,
                        maximumCharacters: state.maximumCharacters) else {
                        throw FactExtractionError.invalidRequest("invalid source continuation")
                    }
                    let request = FactExtractionRequest(sourceID: drawer.id, sourceDigest: digest,
                        sourceText: chunk.text, eligibleSourceSpans: [chunk.span],
                        maximumFacts: extractor.spec.maximumFactsPerSource)
                    let admission = await resourceEligibility()
                    guard admission.runnable else { resourceWaitReason = admission.reason; throw FactExtractionError.unavailable(admission.reason) }
                    let route = try await FactQualificationWorkflow.route(estateID: estateID, source: drawer,
                        chunk: chunk, request: request, extractor: extractor, qualifier: qualifier,
                        policy: qualificationPolicy, languageHint: languageHint,
                        storage: qualificationStorage, now: instant)
                    if route.filteredNegative {
                        state.outcome = .filteredNegative; state.reason = "qualified-negative"
                        state.attempts = 0; state.nextAttemptAt = 0
                        chunks += 1
                    } else {
                    // The floor applies here, at store time, to typed and untyped results alike.
                    let floored = route.shapedResult.map { FactConfidenceFloor.apply(confidenceFloor, to: $0) }
                    let response: FactExtractionResponse
                    // The fact budget is judged on the extractor's own output, before the floor:
                    // a chunk that filled its budget is subdivided whatever the floor later drops.
                    let extractedCount: Int
                    var belowFloor = 0
                    if let raw = route.shapedResult, let shaped = floored {
                        response = shaped.response
                        extractedCount = raw.response.candidates.count
                    } else {
                        let admission = await resourceEligibility()
                        guard admission.runnable else { resourceWaitReason = admission.reason; throw FactExtractionError.unavailable(admission.reason) }
                        let extracted = try await extractor.extract(request)
                        extractedCount = extracted.candidates.count
                        let untyped = FactConfidenceFloor.apply(confidenceFloor, to: extracted)
                        response = untyped.response
                        belowFloor = untyped.rejected.count
                    }
                    if extractedCount >= request.maximumFacts {
                        throw FactExtractionError.needsSubdivision("response reached its fact budget")
                    }
                    // Counted only once the chunk is kept, so a subdivided chunk's halves do not count them twice.
                    rejected += belowFloor
                    state.rejectedCandidates += belowFloor
                    if let shaped = floored {
                        var typed = state.typed ?? TypedFactProgress()
                        rejected += shaped.rejectedReasons.count
                        state.rejectedCandidates += shaped.rejectedReasons.count
                        do {
                            try typed.append(result: shaped, excludedShapeIDs: route.excludedShapeIDs,
                                qualificationWorkKey: route.qualificationWorkKey, request: request, chunk: chunk, spec: extractor.spec,
                                library: extractor.templateLibrary, expectedShapeIDs: FactQualificationWorkflow.supportedShapes(extractor))
                        } catch {
                            state.typed = typed
                            throw error
                        }
                        state.typed = typed
                    }
                    let grounding = FactGroundingValidator.validateChunk(response: response, request: request,
                        chunk: chunk, expectedSpec: extractor.spec)
                    rejected += grounding.rejected.count
                    state.rejectedCandidates += grounding.rejected.count
                    if !grounding.rejected.isEmpty && grounding.accepted.isEmpty {
                        throw FactExtractionError.malformedResponse("all candidates rejected by source grounding")
                    }
                    for candidate in grounding.accepted where state.typed == nil {
                        let key = GeniusLocusKit.factSemanticKey(candidate, digest: digest, spec: extractor.spec)
                        if !state.candidates.contains(where: { GeniusLocusKit.factSemanticKey($0, digest: digest, spec: extractor.spec) == key }) {
                            state.candidates.append(candidate)
                        }
                    }
                    state.readyToPublish = chunk.span.endUTF8Byte == drawer.content.utf8.count
                    let overlap = state.readyToPublish ? "" : String(chunk.text.unicodeScalars.suffix(
                        min(FactGroundingValidator.maximumEvidenceCharacters, max(0, state.maximumCharacters / 4))))
                    state.nextStart = chunk.span.end - overlap.unicodeScalars.count
                    state.nextStartUTF8Byte = chunk.span.endUTF8Byte - overlap.utf8.count
                    state.attempts = 0; state.malformedAttempts = 0; state.nextAttemptAt = 0
                    state.outcome = .partial; state.reason = ""
                    chunks += 1
                    }
                }
            } catch {
                if let resourceWaitReason {
                    state.reason = resourceWaitReason; state.nextAttemptAt = 0; deferred += 1
                } else {
                    failed += 1
                    state.attempts += 1
                    state.reason = String(String(describing: error).prefix(512))
                    switch error {
                    case FactExtractionError.needsSubdivision where state.maximumCharacters > 128:
                        state.maximumCharacters = max(128, state.maximumCharacters / 2)
                        state.outcome = .needsSubdivision; state.nextAttemptAt = 0
                    case FactExtractionError.needsSubdivision, FactExtractionError.invalidRequest:
                        state.outcome = .rejected; rejectedSources += 1
                    case FactExtractionError.malformedResponse:
                        state.malformedAttempts += 1
                        if state.malformedAttempts < 2 {
                            state.maximumCharacters = min(state.maximumCharacters, max(128, state.maximumCharacters / 2))
                            state.outcome = .retryScheduled; state.nextAttemptAt = epoch + 30
                        } else { state.outcome = .rejected; rejectedSources += 1 }
                    case FactExtractionError.unavailable:
                        state.outcome = .blockedProvider; state.nextAttemptAt = epoch + 300
                    default:
                        state.outcome = .retryScheduled
                        state.nextAttemptAt = epoch + min(3600, 30 * pow(2, Double(min(state.attempts - 1, 7))))
                    }
                }
            }
            if state.readyToPublish && state.outcome == .partial, let typed = state.typed, typed.candidates.isEmpty {
                if typed.coverage.validates(sourceUTF8ByteCount: drawer.content.utf8.count, outcome: .completeEmpty) {
                    if (typed.rejectionReasonCounts ?? [:]).values.contains(where: { $0 > 0 }) {
                        state.outcome = .rejected; rejectedSources += 1
                        state.reason = "all source chunks evaluated; every proposed fact was rejected"
                    }
                } else {
                    state.partialPasses = (state.partialPasses ?? 0) + 1
                    state.readyToPublish = false; state.nextStart = 0; state.nextStartUTF8Byte = 0
                    state.reason = "incomplete model relation output; no facts yet; bounded recipe retry"
                    state.nextAttemptAt = epoch + 300
                }
            }
            state.leaseUntil = 0; state.leaseToken = ""
            // Persist the fact timestamp before publication, including crash recovery.
            if state.readyToPublish && state.outcome == .partial && state.factsFiledAt == nil {
                state.factsFiledAt = EpochMillis.from(instant)
            }
            let staged = try JSONEncoder().encode(state)
            guard try await checkpoints.compareAndSwap(id: id, stream: stream,
                expected: claim, payload: staged, stamp: stamp) else { skipped += 1; continue }
            advanced = true
            // Every chunk except a filtered-negative one leaves an attempt
            // record, the one that publishes included (a finished chunk is
            // recorded as partial): the publication's staged result is
            // discarded unless it is accepted or filed, and fact coverage
            // reads the attempt records (never a discardable result) for a
            // source with no accepted completion.
            if state.outcome != .filteredNegative {
                try await FactDerivationAdapter.recordAttempt(estateID: estateID, source: drawer,
                    recipeID: recipeID, spec: extractor.spec, outcome: state.outcome,
                    processedEndUTF8Byte: state.nextStartUTF8Byte, reason: state.reason,
                    derivations: derivations, now: instant, typed: typedHost)
            }
            if upgrade == nil && state.outcome == .rejected {
                // Rejected is settled for this recipe: bits 28 and 29 go on
                // together and the row leaves the debt. The reason stays in
                // the checkpoint row as the analysis corpus.
                _ = try await store.markFactExtractionRejected(
                    sourceID: drawer.id, expectedContent: drawer.content, recipeID: recipeID, now: instant)
            }
            if state.readyToPublish && state.outcome == .partial {
                if let upgrade, try await revalidateUpgrade(upgrade) == nil { deferred += 1; continue }
                // Progress is durable BEFORE publication. If the process dies
                // after the transaction, bit 28 prevents publishing twice.
                let candidates = state.typed?.candidates.map(\.candidate) ?? state.candidates
                let filedAt = Date(timeIntervalSince1970: Double(state.factsFiledAt ?? EpochMillis.from(instant)) / 1000)
                let facts = try candidates.enumerated().map { index, candidate in
                    var key = GeniusLocusKit.factSemanticKey(candidate, digest: digest, spec: extractor.spec)
                    if let typed = state.typed { key += "\u{0}" + (try FactDerivationAdapter.canonicalIdentity(typed.candidates[index].canonicalValue)) }
                    return KGFact(id: GeniusLocusKit.distilledFactID(sourceID: drawer.id, recipeID: recipeID, semanticKey: key),
                        subject: candidate.subject, predicate: candidate.predicate, object: candidate.object,
                        sourceDrawerID: drawer.id, addedBy: "distilled-fact-duty",
                        evidenceQuote: candidate.evidenceQuote, evidenceStart: candidate.evidenceSpan.start,
                        evidenceEnd: candidate.evidenceSpan.end, evidenceStartUTF8Byte: candidate.evidenceSpan.startUTF8Byte,
                        evidenceEndUTF8Byte: candidate.evidenceSpan.endUTF8Byte, sourceDigest: digest,
                        extractorProviderID: extractor.spec.providerID, extractorModelID: extractor.spec.modelID,
                        extractorModelVersion: extractor.spec.modelVersion, extractionSchemaVersion: extractor.spec.schemaVersion,
                        searchProjection: candidate.searchProjection, searchProjectionVersion: FactSearchProjection.version,
                        operationalBitmap: GeniusLocusKit.factOperationalBitmap(kind: extractor.spec.extractorKind,
                            assertion: candidate.assertionKind, confidence: candidate.confidence,
                            judgeSource: state.typed?.candidates[index].judgeSource ?? .local),
                        templateBitmap: state.typed.map { FactDerivationAdapter.templateBitmap($0.candidates[index].canonicalValue) } ?? 0,
                        filedAt: filedAt)
                }
                let published: Int?
                do {
                    if let typed = state.typed {
                        published = try await FactDerivationAdapter.publishTyped(estateID: estateID, source: drawer,
                            recipeID: recipeID, spec: extractor.spec, library: extractor.templateLibrary, facts: facts, progress: typed,
                            store: store, derivations: derivations, now: instant, qualifiedProfile: upgrade?.targetProfile,
                            onDiscardFailure: { id in await recordUndiscarded(id) })
                    } else {
                        published = try await FactDerivationAdapter.publish(estateID: estateID, source: drawer,
                            recipeID: recipeID, spec: extractor.spec, facts: facts,
                            store: store, derivations: derivations, now: instant, qualifiedProfile: upgrade?.targetProfile,
                            onDiscardFailure: { id in await recordUndiscarded(id) })
                    }
                } catch FactPublicationRefusal.sourceChangedDuringExtraction {
                    // The source's access policy or provenance changed while
                    // the model ran. This source's outcome only: its staged
                    // facts were inferred under the old policy, so they are
                    // dropped and the next pass re-runs inference from byte
                    // zero; the extraction debt stays (bit 28 unset) and the
                    // rest of the batch carries on. A provider-upgrade ticket
                    // stays pending: the re-inference serves it. The
                    // partial-pass bound carries over.
                    let refusals = (state.sourceChangeRefusals ?? 0) + 1
                    state.restart(.sameWork, drawer: drawer, digest: digest, recipeID: recipeID,
                        maximumCharacters: extractor.spec.maximumInputCharacters, typed: typedHost)
                    state.reason = FactPublicationRefusal.reason
                    state.sourceChangeRefusals = refusals
                    // The first refusal re-infers on the next run; a source
                    // re-graded under every inference backs off as a failed
                    // attempt does (30 s doubling, capped at an hour), so its
                    // model spend stays bounded.
                    if refusals > 1 {
                        state.nextAttemptAt = epoch + min(3600, 30 * pow(2, Double(min(refusals - 2, 7))))
                    }
                    // A lost swap means another writer moved the checkpoint;
                    // its state stands and this source counts as skipped.
                    try await beforeRefusalReset?(drawer.id)
                    guard try await checkpoints.compareAndSwap(id: id, stream: stream,
                        expected: staged, payload: try JSONEncoder().encode(state), stamp: stamp) else {
                        skipped += 1; continue
                    }
                    refusedSources += 1
                    continue
                }
                if let count = published {
                    filedThisSource = count
                    state.sourceChangeRefusals = nil
                    let complete = state.typed?.coverage.validates(sourceUTF8ByteCount: drawer.content.utf8.count,
                        outcome: facts.isEmpty ? .completeEmpty : .completeWithResults) ?? true
                    if !complete {
                        state.partialPasses = (state.partialPasses ?? 0) + 1
                        state.readyToPublish = false; state.nextStart = 0; state.nextStartUTF8Byte = 0
                        state.reason = "grounded partial facts saved; missing relations remain; bounded recipe retry"
                        state.nextAttemptAt = epoch + 300
                        _ = try await checkpoints.compareAndSwap(id: id, stream: stream,
                            expected: staged, payload: try JSONEncoder().encode(state), stamp: stamp)
                        filed += count
                        continue
                    }
                    completed += 1
                    state.outcome = facts.isEmpty ? .completedEmpty : .completed
                    state.candidates.removeAll()
                    if let typed = state.typed {
                        state.typed = TypedFactProgress(rejectionReasonCounts: typed.rejectionReasonCounts)
                    }
                    _ = try await checkpoints.compareAndSwap(id: id, stream: stream,
                        expected: staged, payload: try JSONEncoder().encode(state), stamp: stamp)
                } else {
                    skipped += 1
                    // Publish declined because the source predicate no
                    // longer matched (content edit, recipe deactivation, or
                    // the source is gone). If the source is now tombstoned
                    // — expunged since this batch was queued — its
                    // checkpoint is truly abandoned: the fact-extraction
                    // debt scan excludes tombstoned drawers, so no future
                    // pass will ever revisit it to clean up the retained
                    // GroundedFactCandidate evidence quotes in `state.candidates`.
                    // Delete the checkpoint outright rather than leaving it
                    // forever. A content-edit or recipe-inactive nil (the
                    // source is still alive) is left alone — a later pass
                    // can still legitimately settle it against fresh
                    // content or the newly active recipe.
                    if let current = try? await store.getDrawer(id: drawer.id), current.tombstonedAt != nil {
                        _ = try? await checkpoints.delete(id: id, stream: stream)
                    }
                }
            }
            if let upgrade {
                let queue = ProviderUpgradeStore(checkpoints: checkpoints)
                if state.outcome == .completed || state.outcome == .completedEmpty {
                    let accepted = try await derivations.accepted(workKey: upgrade.workKey)
                    let replaced = accepted?.packageID == upgrade.targetProfile.packageID
                        && accepted?.providerRecipeID == upgrade.targetProfile.providerRecipeID
                        && accepted?.qualityProfileID == upgrade.targetProfile.qualityProfileID
                    try await queue.finish(id: upgrade.id, state: replaced ? .accepted : .rejected, now: epochMillis)
                } else if state.outcome.isTerminal || state.outcome == .filteredNegative {
                    try await queue.finish(id: upgrade.id, state: .rejected, now: epochMillis)
                }
            }
            filed += filedThisSource
        }
        var report = FactExtractionBatchResult(completedSources: completed, factsFiled: filed,
            candidatesRejected: rejected, skippedSources: skipped, failedSources: failed)
        report.chunksProcessed = chunks; report.scannedSources = drawers.count
        report.deferredSources = deferred; report.inapplicableSources = inapplicable
        report.rejectedSources = rejectedSources
        report.refusedSources = refusedSources
        report.madeProgress = advanced
        return report
    }
}
