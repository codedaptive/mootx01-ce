#if os(macOS)
import Darwin
import Foundation
@testable import MootDaemonProvider
import Testing

@Suite(.sharesProcessEnvironment) struct ResidentLivenessExitProductionEffectsTests {
    @Test func removesRealMarkerAndToleratesMissingMarker() throws {
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try Data("marker".utf8).write(to: file)
        defer { try? FileManager.default.removeItem(at: file) }
        ResidentLivenessExit.Effects.production.removeFile(file)
        #expect(!FileManager.default.fileExists(atPath: file.path))
        ResidentLivenessExit.Effects.production.removeFile(file)
        #expect(!FileManager.default.fileExists(atPath: file.path))
    }

    @Test func closedPipeThrowsWithoutKillingProcess() throws {
        let pipe = Pipe()
        try pipe.fileHandleForReading.close()
        defer { try? pipe.fileHandleForWriting.close() }
        do {
            try ResidentLivenessExit.Effects.writeWithoutBrokenPipeSignal(Data("report\n".utf8), to: pipe.fileHandleForWriting)
            Issue.record("A closed pipe must reject the write")
        } catch {
            let reported = error as NSError
            let underlying = reported.userInfo[NSUnderlyingErrorKey] as? NSError
            #expect((reported.domain == NSPOSIXErrorDomain && reported.code == Int(EPIPE)) ||
                    (underlying?.domain == NSPOSIXErrorDomain && underlying?.code == Int(EPIPE)))
        }
    }

    @Test func handOffRunsOnAnotherThread() {
        let events = GateLivenessEvents()
        let caller = pthread_mach_thread_np(pthread_self())
        ResidentLivenessExit.Effects.production.handOff { events.append(.terminate(75)) }
        #expect(events.waitForTermination())
        #expect(events.value == [.terminate(75)])
        #expect(events.threads.count == 1 && events.threads[0] != caller)
    }
}
#endif
