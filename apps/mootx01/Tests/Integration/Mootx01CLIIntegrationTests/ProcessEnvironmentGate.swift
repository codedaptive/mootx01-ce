// ProcessEnvironmentGate.swift
//
// A reader/writer gate over this test process's environment. Two suites write it:
// DrainWriteAheadLogIntegrationTests and DrainDutyPassInstantTests, both through
// `DrainDutyPassFixture.withSubjectRiderOff`, set MOOTX01_SUBJECT_RIDER on the process, because drain
// reads the rider from ProcessInfo (DrainCommand+settle.swift:88), not through the CLI's
// environment seam (`Mootx01Environment`). A suite that reads the process environment while
// it runs (through `Mootx01Environment.current`'s fallback to ProcessInfo, a ProcessInfo
// copy handed to a child process, code its runs reach, or a child `Process` spawned without
// an explicit `environment`, which inherits it) runs inside `shared`
// (`.sharesProcessEnvironment`), and each drain test's write runs inside `exclusive`.
//
// Every suite in this target that reads the process environment while it runs carries the
// trait, so the drain tests are excluded from those suites. A suite that does not read it is
// not gated and runs beside the drain tests. The gate goes when drain reads the rider
// through the seam.
//
// Writer-preferring: once an `exclusive` caller waits, new `shared` callers queue behind
// it, so a steady stream of readers cannot starve the writer.

actor ProcessEnvironmentGate {
    private static let instance = ProcessEnvironmentGate()

    private var readers = 0
    private var writing = false
    private var waitingWriters: [CheckedContinuation<Void, Never>] = []
    private var waitingReaders: [CheckedContinuation<Void, Never>] = []

    /// Run `body` while no `exclusive` body runs; any number of `shared` bodies run together.
    static func shared<T>(_ body: () async throws -> T) async rethrows -> T {
        await instance.enterShared()
        do {
            let result = try await body()
            await instance.leaveShared()
            return result
        } catch {
            await instance.leaveShared()
            throw error
        }
    }

    /// Run `body` while no other body, `shared` or `exclusive`, runs.
    static func exclusive<T>(_ body: () async throws -> T) async rethrows -> T {
        await instance.enterExclusive()
        do {
            let result = try await body()
            await instance.leaveExclusive()
            return result
        } catch {
            await instance.leaveExclusive()
            throw error
        }
    }

    private func enterShared() async {
        guard writing || !waitingWriters.isEmpty else {
            readers += 1
            return
        }
        await withCheckedContinuation { waitingReaders.append($0) }
    }

    private func leaveShared() {
        readers -= 1
        guard readers == 0, !waitingWriters.isEmpty else { return }
        writing = true
        waitingWriters.removeFirst().resume()
    }

    private func enterExclusive() async {
        guard writing || readers > 0 else {
            writing = true
            return
        }
        await withCheckedContinuation { waitingWriters.append($0) }
    }

    /// Hands the gate to the next waiting writer, or else admits every waiting reader.
    private func leaveExclusive() {
        guard waitingWriters.isEmpty else {
            waitingWriters.removeFirst().resume()
            return
        }
        writing = false
        readers += waitingReaders.count
        waitingReaders.forEach { $0.resume() }
        waitingReaders.removeAll()
    }
}
