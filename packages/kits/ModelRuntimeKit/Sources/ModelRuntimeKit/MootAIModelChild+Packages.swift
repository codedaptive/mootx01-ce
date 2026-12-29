#if os(macOS)
import Foundation

/// Packages loaded through the child: their loads, their requests and their unloads.
extension MootAIModelChild {
    func backend(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?) async throws -> MootAIBackend {
        let packageID = descriptor.packageID
        packages[packageID] = .init(descriptor: descriptor, judgeTemplateSHA256: judgeTemplateSHA256)
        addMemoryOwner(packageID)
        // The load's exchange readies the child (`readyChild`), right before it
        // writes: a child readied earlier could exit in between and be counted
        // toward the breaker as if a request had died on it.
        do {
            try await ensureLoaded(packageID)
        } catch {
            forget(packageID)
            throw error
        }
        return MootAIBackend(child: self, packageID: packageID)
    }

    /// Classify `request` with `packageID`. The watchdog is the request's
    /// deadline plus `exchangeGraceSeconds`.
    ///
    /// - Throws: `ModelEngineRefusal` when the child's final answer is
    ///   `resourceDenied` with errorCode `waiting` (`checkedRun`); otherwise as
    ///   `served`.
    func classify(packageID: String, _ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard packages[packageID] != nil else { throw RuntimeFailure.unsupportedPackage }
        let deadline = UnixMilliseconds.from(request.deadline)
        let (response, _) = try await served(model: packageID, packageID: packageID,
            timeoutSeconds: MootAIChild.exchangeTimeout(deadline: deadline, fallback: 60), answersWork: true,
            check: { try Self.checkedRun(packageID: packageID, $0) }) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, classify: .init(
                packageID: packageID, text: request.text,
                labels: request.labels.map { .init(id: $0.id, text: $0.text) }, multiLabel: request.multiLabel,
                taskRecipe: request.taskRecipe, limit: request.limit, deadlineUnixMilliseconds: deadline))
        }
        guard let output = response.classification else {
            throw MootAIFailure.malformedResponse("mootai answered a classification without one")
        }
        return RuntimeClassification(requestID: request.requestID,
            scores: output.scores.map { RuntimeScore(labelID: $0.labelID, value: $0.value) },
            coveredLabels: output.coveredLabels, truncated: output.truncated)
    }

    /// Run `request` as a structured generation of `packageID` (LLMLingua's
    /// token scores); the watchdog as for `classify`.
    ///
    /// - Throws: `RuntimeFailure.inferenceFailed` for a rendered input that is
    ///   not UTF-8 (the wire carries text); otherwise as `classify`.
    func generate(packageID: String, _ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        guard packages[packageID] != nil else { throw RuntimeFailure.unsupportedPackage }
        guard let input = String(data: request.renderedInput, encoding: .utf8) else { throw RuntimeFailure.inferenceFailed }
        let deadline = UnixMilliseconds.from(request.deadline)
        let (response, _) = try await served(model: packageID, packageID: packageID,
            timeoutSeconds: MootAIChild.exchangeTimeout(deadline: deadline, fallback: 60), answersWork: true,
            check: { try Self.checkedRun(packageID: packageID, $0) }) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, generate: .init(
                packageID: packageID, renderedInput: input, maximumOutputTokens: request.maximumOutputTokens,
                deadlineUnixMilliseconds: deadline))
        }
        guard let output = response.generation else {
            throw MootAIFailure.malformedResponse("mootai answered a generation without one")
        }
        return RuntimeGeneration(bytes: Data(output.text.utf8), stopReason: output.stopReason,
                                 inputTokens: output.inputTokens, outputTokens: output.outputTokens)
    }

    /// Drop `packageID`: unloaded in the child if it runs there. A child left
    /// hosting nothing exits.
    func unload(packageID: String) async {
        let loaded = childPackages.contains(packageID)
        forget(packageID)
        guard !stopIfUnused() else { return }
        guard loaded, child != nil else { return }
        _ = try? await served(model: nil, timeoutSeconds: nil, answersWork: false) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id,
                  classifierUnload: .init(packageID: packageID))
        }
    }

    func forget(_ packageID: String) {
        packages[packageID] = nil
        childPackages.remove(packageID)
        removeMemoryOwner(packageID)
    }

    @discardableResult
    func stopIfUnused() -> Bool {
        guard packages.isEmpty, hosting.isEmpty, child != nil, inFlight.isEmpty else { return false }
        stopChild()
        return true
    }

    func ensureLoaded(_ packageID: String) async throws {
        while loadingPackages.contains(packageID) { await waitForChange() }
        guard !childPackages.contains(packageID), let load = packages[packageID] else { return }
        loadingPackages.insert(packageID)
        defer { loadingPackages.remove(packageID); wake() }
        let (response, answeredBy) = try await served(model: packageID, timeoutSeconds: nil, answersWork: false) { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id, classifierLoad: load)
        }
        guard response.acknowledgedPackageID == packageID else {
            throw MootAIFailure.malformedResponse("mootai acknowledged another package")
        }
        // A load answered by a child that has since been replaced is not in the new one.
        if launches == answeredBy, child != nil { childPackages.insert(packageID) }
    }
}
#endif
