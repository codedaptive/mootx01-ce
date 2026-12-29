import PersistenceKit

extension InvertedIndexStore {
    private enum BuildStop: Error { case busy, gaveWay }

    func buildAside(
        waitForWriters: Bool = true, mayContinue: @escaping @Sendable () async -> Bool
    ) async throws -> BM25AsideBuildOutcome {
        let current = try await liveCounts()
        guard asideBytes == nil, waitForWriters || buildsOnQuery else { return .busy }
        guard reserveAside(current) else { return .refused }
        let token = asideToken
        while true {
            do {
                let index = try await readAside(token: token, mayContinue: mayContinue)
                guard asideLog?.token == token else { return refusedToken == token ? .refused : .busy }
                return .built(index, token: token)
            } catch BuildStop.busy {
                if waitForWriters, await waitForReadPoint(token: token) { continue }
                closeAside(token: token)
                return refusedToken == token ? .refused : .busy
            } catch {
                closeAside(token: token)
                if case BuildStop.gaveWay = error { return .gaveWay }
                throw error
            }
        }
    }

    private nonisolated func readAside(
        token: UInt64, mayContinue: @escaping @Sendable () async -> Bool
    ) async throws -> BM25ResidentIndex {
        let (frequencies, lengths) = try await storage.transaction(isolation: .repeatableRead) { txn in
            guard await self.takeReadPoint(token: token) else { throw BuildStop.busy }
            let afterPage: @Sendable () async throws -> Void = {
                guard await self.openAsideLog(token: token) else { throw BuildStop.busy }
                #if DEBUG
                await self.holdAsideBuild(token: token)
                #endif
                let gate = Task.detached(priority: Task.currentPriority, operation: mayContinue)
                let allowed = await withTaskCancellationHandler {
                    await gate.value
                } onCancel: {
                    gate.cancel()
                }
                guard allowed else { throw BuildStop.gaveWay }
            }
            let frequencies = try await self.loadTermFreqsTransient(from: txn.rowStore, afterPage: afterPage)
            let lengths = try await self.loadDocLengthsTransient(from: txn.rowStore, afterPage: afterPage)
            return (frequencies, lengths)
        }
        return BM25ResidentIndex(termFreqs: frequencies, docLengths: lengths)
    }
}
