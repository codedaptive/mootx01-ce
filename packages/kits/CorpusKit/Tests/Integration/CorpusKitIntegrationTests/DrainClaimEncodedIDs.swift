import Foundation

actor DrainClaimEncodedIDs {
    private(set) var ids: [String] = []
    private var waiter: (Set<String>, CheckedContinuation<Set<String>?, Never>, Task<Void, Never>)?

    func append(_ values: [String]) {
        ids.append(contentsOf: values)
        guard let (expected, continuation, timeout) = waiter,
              expected.isSubset(of: Set(ids)) else { return }
        waiter = nil
        timeout.cancel()
        continuation.resume(returning: Set(ids))
    }

    func waitFor(_ expected: Set<String>, timeout duration: Duration = .seconds(30)) async -> Set<String>? {
        if expected.isSubset(of: Set(ids)) { return Set(ids) }
        return await withCheckedContinuation { continuation in
            let timeout = Task {
                try? await Task.sleep(for: duration)
                if !Task.isCancelled { expire() }
            }
            waiter = (expected, continuation, timeout)
        }
    }

    private func expire() {
        guard let (_, continuation, _) = waiter else { return }
        waiter = nil
        continuation.resume(returning: nil)
    }
}
