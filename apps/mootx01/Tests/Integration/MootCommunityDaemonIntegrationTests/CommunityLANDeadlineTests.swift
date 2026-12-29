import Darwin
import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite("CommunityLAN slow client", .timeLimit(.minutes(2)))
struct CommunityLANDeadlineTests {
    @Test func silentClientLosesOnlyItsConnection() async throws {
        let fixture = try CommunityLANDeadlineFixture(ids: ["rec-a", "rec-b"])
        defer { fixture.remove() }
        // A 2 s deadline against the 1 s poll below: a stop() that does not wait leaves the
        // socket open past the poll, and the 5 s stop bound clears the deadline by seconds.
        let coordinator = CommunityLANCoordinator(layoutURL: fixture.root, hasAuthority: true, ioDeadlineSeconds: 2)
        defer { Task { _ = await coordinator.stop() } }
        let started = await coordinator.start()
        let endpoint = try #require(lanField(started, "endpoint"))
        let port = try #require(URL(string: endpoint)?.port.flatMap(UInt16.init(exactly:)))
        let token = try #require(await coordinator.testToken())
        let silent = try lanConnect(port)
        defer { close(silent) }

        let answer = try? lanGET(port, path: "/records", token: token)
        #expect(answer?.0 == 200, "the second client must receive HTTP 200 while the silent client stays connected")
        if let body = answer?.1 {
            let ids = try? JSONSerialization.jsonObject(with: body) as? [String]
            #expect(ids == ["rec-a", "rec-b"])
        }
        var byte: UInt8 = 0
        let beforeStop = recv(silent, &byte, 1, MSG_DONTWAIT)
        let beforeError = errno
        #expect(beforeStop == -1 && (beforeError == EAGAIN || beforeError == EWOULDBLOCK),
                "the silent client must still be open with no answer before stop()")
        let stopped = await lanStopBounded(coordinator)
        #expect(stopped == "stopped", "stop() must return stopped with the silent client still open")
        var event = pollfd(fd: silent, events: Int16(POLLIN), revents: 0)
        let ready = poll(&event, 1, 1000)
        #expect(ready > 0 && event.revents & Int16(POLLIN) != 0, "the silent client must become readable after stop()")
        let afterStop = recv(silent, &byte, 1, MSG_DONTWAIT)
        #expect(afterStop == 0, "the silent client must reach EOF without an answer after stop() returns")
    }

    @Test func nonReadingClientLosesOnlyItsConnection() async throws {
        let ids = ["rec-target"] + (0..<2500).map { "rec-\($0)-" + String(repeating: "x", count: 4096) }
        let fixture = try CommunityLANDeadlineFixture(ids: ids)
        defer { fixture.remove() }
        let coordinator = CommunityLANCoordinator(layoutURL: fixture.root, hasAuthority: true, ioDeadlineSeconds: 1)
        defer { Task { _ = await coordinator.stop() } }
        let started = await coordinator.start()
        let endpoint = try #require(lanField(started, "endpoint"))
        let port = try #require(URL(string: endpoint)?.port.flatMap(UInt16.init(exactly:)))
        let token = try #require(await coordinator.testToken())
        let stalled = try lanConnect(port, smallWindow: true)
        defer { close(stalled) }
        try lanSend(stalled, path: "/records", token: token)
        let answerStarted = lanAnswerStarted(stalled)
        #expect(answerStarted, "the server must start the large answer before the second request")

        let answer = try? lanGET(port, path: "/records/rec-target", token: token)
        #expect(answer?.0 == 200, "the second client must receive HTTP 200 while the first does not read")
        if let body = answer?.1 {
            let record = try? JSONSerialization.jsonObject(with: body) as? [String: Any]
            #expect(record?["recordID"] as? String == "rec-target")
        }
        // After the second answer, leave the window closed past the write deadline before counting bytes.
        if answer?.0 == 200 {
            try await Task.sleep(for: .seconds(2))
            let received = try? lanReadToEOF(stalled)
            let fullBodyLowerBound = ids.reduce(0) { $0 + $1.utf8.count }
            #expect(received != nil, "the server must close the non-reading client")
            #expect((received?.count ?? fullBodyLowerBound) < fullBodyLowerBound,
                    "the non-reading client must receive less than the full answer")
        }
        let stopped = await lanStopBounded(coordinator)
        #expect(stopped == "stopped", "stop() must return stopped with the stalled client still open")
    }

    @Test func seventeenthConnectionIsAnsweredBusy() async throws {
        let fixture = try CommunityLANDeadlineFixture(ids: ["rec-a"])
        defer { fixture.remove() }
        let coordinator = CommunityLANCoordinator(layoutURL: fixture.root, hasAuthority: true, ioDeadlineSeconds: 1)
        defer { Task { _ = await coordinator.stop() } }
        let started = await coordinator.start()
        let endpoint = try #require(lanField(started, "endpoint"))
        let port = try #require(URL(string: endpoint)?.port.flatMap(UInt16.init(exactly:)))
        let token = try #require(await coordinator.testToken())
        var silent: [Int32] = []
        defer { silent.forEach { close($0) } }
        for _ in 0..<16 { silent.append(try lanConnect(port)) }

        let busy = try lanConnect(port)
        defer { close(busy) }
        try lanSend(busy, path: "/records", token: token)
        let response = try ManagerLaneDeadlineClient.readToEnd(busy)
        let separator = try #require(response.range(of: Data("\r\n\r\n".utf8)))
        let header = String(decoding: response[..<separator.lowerBound], as: UTF8.self)
        let lines = header.components(separatedBy: "\r\n")
        #expect(lines.first?.split(separator: " ").dropFirst().first == "503")
        #expect(lines.dropFirst().contains { $0.lowercased() == "retry-after: 1" })
        let body = try? JSONSerialization.jsonObject(with: Data(response[separator.upperBound...])) as? [String: String]
        #expect(body == ["error": "busy"])

        for fd in silent {
            let bytes = try? lanReadToEOF(fd)
            #expect(bytes?.isEmpty == true, "each silent client must be closed without an answer")
        }
        let deadline = ContinuousClock.now + .seconds(10)
        var answer = try? lanGET(port, path: "/records", token: token)
        while answer?.0 == 503 && ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(50))
            answer = try? lanGET(port, path: "/records", token: token)
        }
        #expect(answer?.0 == 200, "the listener must serve a fresh client after the slots are freed")
        let stopped = await lanStopBounded(coordinator)
        #expect(stopped == "stopped", "stop() must return stopped")
    }
}
