import Testing

// Exercises shared overlap, exclusion, queued writer ordering, and release on throw.
// Each test uses a private mutex so its scheduling is independent of global telemetry tests.

private actor SharedHolderCount {
    private var count = 0

    func enter() -> Int {
        count += 1
        return count
    }

    func leave() {
        count -= 1
    }
}

private actor LockEvents {
    private var events: [String] = []

    func record(_ event: String) {
        events.append(event)
    }

    func snapshot() -> [String] {
        events
    }
}

private enum LockTestError: Error {
    case expected
}

private func checkExclusion(
    _ mutex: IntellectusTestMutex,
    holderExclusive: Bool,
    waiterExclusive: Bool
) async {
    let events = LockEvents()
    await mutex.acquire(exclusive: holderExclusive)
    await events.record("holder entered")

    let waiter = Task {
        await mutex.acquire(exclusive: waiterExclusive)
        await events.record("waiter entered")
        await mutex.release(exclusive: waiterExclusive)
    }
    while await mutex.queuedWaiterCount < 1 {
        await Task.yield()
    }
    #expect(await events.snapshot() == ["holder entered"])
    await events.record("holder left")
    await mutex.release(exclusive: holderExclusive)
    await waiter.value
    #expect(await events.snapshot() == ["holder entered", "holder left", "waiter entered"])
}

@Suite struct IntellectusTestLockTests {
    @Test func sharedHoldersOverlap() async {
        let mutex = IntellectusTestMutex()
        let holders = SharedHolderCount()
        let (entered, enteredSignal) = AsyncStream<Void>.makeStream()
        let (leave, leaveSignal) = AsyncStream<Void>.makeStream()

        let first = Task {
            await mutex.acquire(exclusive: false)
            _ = await holders.enter()
            enteredSignal.yield(())
            for await _ in leave { break }
            await holders.leave()
            await mutex.release(exclusive: false)
        }

        var entries = entered.makeAsyncIterator()
        _ = await entries.next()
        await mutex.acquire(exclusive: false)
        #expect(await holders.enter() == 2)
        await holders.leave()
        await mutex.release(exclusive: false)
        leaveSignal.yield(())
        await first.value
        enteredSignal.finish()
        leaveSignal.finish()
    }

    @Test func exclusiveExcludesShared() async {
        let mutex = IntellectusTestMutex()
        await checkExclusion(mutex, holderExclusive: true, waiterExclusive: false)
        await checkExclusion(mutex, holderExclusive: false, waiterExclusive: true)
    }

    @Test func exclusiveExcludesExclusive() async {
        let mutex = IntellectusTestMutex()
        await checkExclusion(mutex, holderExclusive: true, waiterExclusive: true)
    }

    @Test func queuedWriterIsNotStarved() async {
        let mutex = IntellectusTestMutex()
        let events = LockEvents()
        let (writerEntered, writerEnteredSignal) = AsyncStream<Void>.makeStream()
        let (writerLeave, writerLeaveSignal) = AsyncStream<Void>.makeStream()
        let (readerEntered, readerEnteredSignal) = AsyncStream<Void>.makeStream()
        let (readerTwoLeave, readerTwoLeaveSignal) = AsyncStream<Void>.makeStream()
        let (readerThreeLeave, readerThreeLeaveSignal) = AsyncStream<Void>.makeStream()

        await mutex.acquire(exclusive: false)
        await events.record("A entered")
        let writer = Task {
            await mutex.acquire(exclusive: true)
            await events.record("W entered")
            writerEnteredSignal.yield(())
            for await _ in writerLeave { break }
            await events.record("W left")
            await mutex.release(exclusive: true)
        }
        while await mutex.queuedWaiterCount < 1 {
            await Task.yield()
        }

        func startReader(_ name: String, leave: AsyncStream<Void>) -> Task<Void, Never> {
            Task {
                await mutex.acquire(exclusive: false)
                await events.record("\(name) entered")
                readerEnteredSignal.yield(())
                for await _ in leave { break }
                await mutex.release(exclusive: false)
            }
        }

        let readerTwo = startReader("S2", leave: readerTwoLeave)
        while await mutex.queuedWaiterCount < 2 {
            await Task.yield()
        }
        let readerThree = startReader("S3", leave: readerThreeLeave)
        while await mutex.queuedWaiterCount < 3 {
            await Task.yield()
        }

        await events.record("A left")
        await mutex.release(exclusive: false)
        var writerEntries = writerEntered.makeAsyncIterator()
        _ = await writerEntries.next()
        #expect(await events.snapshot() == ["A entered", "A left", "W entered"])
        writerLeaveSignal.yield(())

        var readerEntries = readerEntered.makeAsyncIterator()
        _ = await readerEntries.next()
        _ = await readerEntries.next()
        let recorded = await events.snapshot()
        #expect(Array(recorded.prefix(4)) == ["A entered", "A left", "W entered", "W left"])
        #expect(recorded.count == 6)
        #expect(Set(recorded.suffix(2)) == Set(["S2 entered", "S3 entered"]))
        readerTwoLeaveSignal.yield(())
        readerThreeLeaveSignal.yield(())
        await writer.value
        await readerTwo.value
        await readerThree.value
        writerEnteredSignal.finish()
        writerLeaveSignal.finish()
        readerEnteredSignal.finish()
        readerTwoLeaveSignal.finish()
        readerThreeLeaveSignal.finish()
    }

    @Test func queuedWaitersAreAdmittedInArrivalOrder() async {
        let mutex = IntellectusTestMutex()
        let events = LockEvents()
        let (entries, entrySignal) = AsyncStream<String>.makeStream()
        let (w1Leave, w1Signal) = AsyncStream<Void>.makeStream()
        let (w2Leave, w2Signal) = AsyncStream<Void>.makeStream()
        let (r1Leave, r1Signal) = AsyncStream<Void>.makeStream()
        let (r2Leave, r2Signal) = AsyncStream<Void>.makeStream()
        let (w3Leave, w3Signal) = AsyncStream<Void>.makeStream()

        await mutex.acquire(exclusive: true)
        await events.record("H entered")

        func startWaiter(
            _ name: String,
            exclusive: Bool,
            leave: AsyncStream<Void>
        ) -> Task<Void, Never> {
            Task {
                await mutex.acquire(exclusive: exclusive)
                await events.record("\(name) entered")
                entrySignal.yield(name)
                for await _ in leave { break }
                await events.record("\(name) left")
                await mutex.release(exclusive: exclusive)
            }
        }

        let w1 = startWaiter("W1", exclusive: true, leave: w1Leave)
        while await mutex.queuedWaiterCount < 1 { await Task.yield() }
        let w2 = startWaiter("W2", exclusive: true, leave: w2Leave)
        while await mutex.queuedWaiterCount < 2 { await Task.yield() }
        let r1 = startWaiter("R1", exclusive: false, leave: r1Leave)
        while await mutex.queuedWaiterCount < 3 { await Task.yield() }
        let r2 = startWaiter("R2", exclusive: false, leave: r2Leave)
        while await mutex.queuedWaiterCount < 4 { await Task.yield() }
        let w3 = startWaiter("W3", exclusive: true, leave: w3Leave)
        while await mutex.queuedWaiterCount < 5 { await Task.yield() }

        func finishWaiters() async {
            w1Signal.finish()
            w2Signal.finish()
            r1Signal.finish()
            r2Signal.finish()
            w3Signal.finish()
            await w1.value
            await w2.value
            await r1.value
            await r2.value
            await w3.value
            entrySignal.finish()
        }

        #expect(await events.snapshot() == ["H entered"])
        await events.record("H left")
        await mutex.release(exclusive: true)
        var admissions = entries.makeAsyncIterator()

        let first = await admissions.next()
        #expect(first == "W1")
        guard first == "W1" else {
            await finishWaiters()
            return
        }
        #expect(await events.snapshot() == ["H entered", "H left", "W1 entered"])
        w1Signal.yield(())

        let second = await admissions.next()
        #expect(second == "W2")
        guard second == "W2" else {
            await finishWaiters()
            return
        }
        #expect(await events.snapshot() == [
            "H entered", "H left", "W1 entered", "W1 left", "W2 entered"
        ])
        w2Signal.yield(())

        let firstReader = await admissions.next()
        #expect(firstReader == "R1" || firstReader == "R2")
        guard firstReader == "R1" || firstReader == "R2" else {
            await finishWaiters()
            return
        }
        let secondReader = await admissions.next()
        #expect(Set([firstReader ?? "", secondReader ?? ""]) == Set(["R1", "R2"]))
        guard Set([firstReader ?? "", secondReader ?? ""]) == Set(["R1", "R2"]) else {
            await finishWaiters()
            return
        }
        let batchEvents = await events.snapshot()
        #expect(Array(batchEvents.prefix(6)) == [
            "H entered", "H left", "W1 entered", "W1 left", "W2 entered", "W2 left"
        ])
        #expect(batchEvents.count == 8)
        #expect(Set(batchEvents.suffix(2)) == Set(["R1 entered", "R2 entered"]))
        #expect(await mutex.queuedWaiterCount == 1)
        r1Signal.yield(())
        r2Signal.yield(())

        let last = await admissions.next()
        #expect(last == "W3")
        let finalEvents = await events.snapshot()
        #expect(finalEvents.count == 11)
        #expect(Set(finalEvents.dropFirst(8).prefix(2)) == Set(["R1 left", "R2 left"]))
        #expect(finalEvents.last == "W3 entered")
        await finishWaiters()
    }

    @Test func releaseOnThrow() async {
        let mutex = IntellectusTestMutex()

        for exclusive in [false, true] {
            do {
                let _: Void = try await withIntellectusTestMutex(mutex, exclusive: exclusive) {
                    throw LockTestError.expected
                }
                Issue.record("The body should throw")
            } catch LockTestError.expected {
                // An exclusive successor needs the throw path to release either mode.
            } catch {
                Issue.record("Unexpected error: \(error)")
            }

            let result = try? await withIntellectusTestMutex(mutex, exclusive: true) { 17 }
            #expect(result == 17)
        }
    }
}
