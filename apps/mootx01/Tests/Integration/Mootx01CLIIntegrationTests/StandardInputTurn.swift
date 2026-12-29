// StandardInputTurn.swift
//
// The process-wide turn at descriptor 0: `FormatStampFixture.withStandardInputAtEnd`
// callers wait here, so no two of them redirect it at once.

actor StandardInputTurn {
    static let shared = StandardInputTurn()
    private var taken = false
    private var waiting: [CheckedContinuation<Void, Never>] = []

    func take() async {
        guard taken else {
            taken = true
            return
        }
        await withCheckedContinuation { waiting.append($0) }
    }

    /// Hands the turn to the longest waiter, or frees it.
    func give() {
        guard !waiting.isEmpty else {
            taken = false
            return
        }
        waiting.removeFirst().resume()
    }
}
