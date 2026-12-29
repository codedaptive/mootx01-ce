import Foundation

extension ModelHost {
    public func recheckAfterCompile(model: String, unit: ModelComputeUnit, compiles: [ModelUnitCompile],
                                    queueHoldsMore: Bool) {
        let landed = compiles.contains {
            $0.model == model && $0.unit == unit && ($0.outcome == .compiled || $0.outcome == .alreadyCompiled)
        } ? unit : nil
        if states[model] != nil {
            moveUp(model, landed: landed, queueHoldsMore: queueHoldsMore)
        } else if inFlight.keys.contains(where: { $0.model == model }) {
            let best = [landedDuringLoad[model]?.unit, landed].compactMap { $0 }.min { $0.isAbove($1) }
            guard let best else { return }
            landedDuringLoad[model] = (best, queueHoldsMore)
        }
    }

    public nonisolated func recheckingAfterCompiles(on queue: ModelCompileAheadQueue) {
        let id = queue.onCompiled { [weak self] model, unit, compiles in
            await self?.recheckAfterCompile(model: model, unit: unit, compiles: compiles,
                                            queueHoldsMore: await queue.holdsJob(for: model))
        }
        compileHooks.withLock { $0.append((queue, id)) }
    }

    func settle(_ status: ModelLoadStatus, waitingOnCompile waits: Bool = false) {
        states[status.model] = status
        if waits {
            waitingOnCompile.insert(status.model)
        } else {
            waitingOnCompile.remove(status.model)
        }
        if let held = heldMoveUps[status.model],
           status.state != .runningLower || !(status.unit.map(held.isAbove) ?? false) {
            heldMoveUps[status.model] = nil
        }
        guard let landed = landedDuringLoad.removeValue(forKey: status.model) else { return }
        moveUp(status.model, landed: landed.unit, queueHoldsMore: landed.held)
    }

    func forgetLandedUnlessLoading(_ model: String) {
        guard states[model] == nil, !inFlight.keys.contains(where: { $0.model == model }) else { return }
        landedDuringLoad[model] = nil
    }

    func forgetMoveUp(_ model: String) {
        landedDuringLoad[model] = nil
        heldMoveUps[model] = nil
    }

    private func moveUp(_ model: String, landed: ModelComputeUnit?, queueHoldsMore: Bool) {
        guard let status = states[model] else { return }
        if landed != nil, status.state == .waiting, waitingOnCompile.contains(model) {
            states[model] = nil
            waitingOnCompile.remove(model)
            forgetMoveUp(model)
            return
        }
        guard status.state == .runningLower, let unit = status.unit else { return }
        if let landed, landed.isAbove(heldMoveUps[model] ?? status.moveUpUnit ?? unit),
           !(landed == .neuralEngine && ModelProcessPolicy.gpuFirstModels.contains(model)) {
            heldMoveUps[model] = landed
        }
        guard !queueHoldsMore, let target = heldMoveUps.removeValue(forKey: model) else { return }
        states[model] = ModelLoadStatus(model: model, state: .runningLower, unit: unit,
                                        reason: ModelLoadStatus.movingUpReason(to: target))
    }
}

private extension ModelComputeUnit {
    func isAbove(_ other: ModelComputeUnit) -> Bool {
        fallbackOrder.dropFirst().contains(other)
    }
}
