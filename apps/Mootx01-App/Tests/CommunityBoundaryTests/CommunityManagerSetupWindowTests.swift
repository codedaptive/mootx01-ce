// Kept over 150 lines: one suite's tests of opening, dismissing and logging the manager setup window; test files here are split only past 300 lines.
import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

@Suite("Community manager setup window")
struct CommunityManagerSetupWindowTests {
    @MainActor
    @Test func openedSendsOneParameterlessRequest() async throws {
        let transport = SetupWindowTransport()
        let model = makeSetupWindowModel(transport: transport)
        await model.start()
        #expect(model.isEstateReady)

        await model.openManagerSetupWindow()

        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("K7Q2-9XPM")))
        #expect(!model.isOpeningManagerSetupWindow)
        let requests = await transport.setupRequests
        #expect(requests.count == 1)
        let request = try #require(requests.first)
        #expect(request.method == "mootx01/manager/open-setup-window")
        #expect(request.params == nil)
        #expect(request.id != nil)
    }

    @MainActor
    @Test func rpcRefusalIsPublishedAndExplained() async {
        let transport = SetupWindowTransport(refuse: true)
        let model = makeSetupWindowModel(transport: transport)
        await model.start()
        await model.openManagerSetupWindow()

        #expect(model.managerSetupWindow == .refused(.rpcError(code: -32601)))
        #expect(CommunityManagerSetupWindowPresentation.statusText(.refused(.rpcError(code: -32601))) == "The daemon declined to open a setup window.")
        #expect(!model.isOpeningManagerSetupWindow)
    }

    @MainActor
    @Test func openingWithoutConnectionSendsNothing() async {
        let transport = SetupWindowTransport()
        let model = makeSetupWindowModel(transport: transport)
        await model.openManagerSetupWindow()

        #expect(model.managerSetupWindow == .daemonUnavailable(.noConnection))
        #expect(CommunityManagerSetupWindowPresentation.statusText(.daemonUnavailable(.noConnection)) == "The daemon could not be reached, so no setup code was received. Make sure the daemon is running, then try again.")
        #expect(await transport.setupRequests.isEmpty)
        #expect(!model.isOpeningManagerSetupWindow)
    }

    @MainActor
    @Test func openingWithoutReadyEstateSendsNothing() async {
        let transport = SetupWindowTransport()
        let model = makeSetupWindowModel(transport: transport, matchingEstate: false)
        await model.start()
        #expect(!model.isEstateReady)
        await model.openManagerSetupWindow()
        #expect(model.managerSetupWindow == .daemonUnavailable(.noConnection))
        #expect(await transport.setupRequests.isEmpty)
    }

    @MainActor
    @Test func openedCodeNeverAppearsInLogsOrStatus() async {
        let transport = SetupWindowTransport()
        let model = makeSetupWindowModel(transport: transport)
        let log = SetupWindowLog()
        model.managerSetupLog = { line in log.append(line) }
        await model.start()
        await model.openManagerSetupWindow()

        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("K7Q2-9XPM")))
        #expect(log.lines == ["Manager setup window opened"])
        #expect(!log.lines.contains { $0.contains("K7Q2-9XPM") })
        #expect(!model.status.contains("K7Q2-9XPM"))
        #expect(!(model.statusTechnicalDetail ?? "").contains("K7Q2-9XPM"))
        #expect(!String(describing: model.managerSetupWindow).contains("K7Q2-9XPM"))
    }

    @MainActor
    @Test func eachCompletedOpenLogsItsOutcome() async {
        let transport = SetupWindowTransport(refuse: true)
        let model = makeSetupWindowModel(transport: transport)
        let log = SetupWindowLog()
        model.managerSetupLog = { line in log.append(line) }
        await model.openManagerSetupWindow()
        await model.start()
        await model.openManagerSetupWindow()
        #expect(log.lines == ["Manager setup window unavailable: no daemon connection", "Manager setup window refused: RPC error -32601"])
    }

    @MainActor
    @Test func dismissClearsShownCode() async {
        let model = makeSetupWindowModel(transport: SetupWindowTransport())
        await model.start()
        await model.openManagerSetupWindow()
        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("K7Q2-9XPM")))
        model.dismissManagerSetupWindow()
        #expect(model.managerSetupWindow == nil)
    }

    @MainActor
    @Test func startClearsShownCode() async {
        let model = makeSetupWindowModel(transport: SetupWindowTransport())
        await model.start()
        await model.openManagerSetupWindow()
        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("K7Q2-9XPM")))
        await model.start()
        #expect(model.managerSetupWindow == nil)
    }

    @MainActor
    @Test func dismissDuringOpenDiscardsLateCodeAndLog() async {
        let transport = SetupWindowTransport(holdFirst: true)
        let model = makeSetupWindowModel(transport: transport)
        let log = SetupWindowLog()
        model.managerSetupLog = { line in log.append(line) }
        await model.start()
        let opening = Task { await model.openManagerSetupWindow() }
        await transport.waitUntilFirstHeld()
        #expect(model.isOpeningManagerSetupWindow)

        model.dismissManagerSetupWindow()
        await transport.releaseFirst()
        await opening.value

        #expect(model.managerSetupWindow == nil)
        #expect(!model.isOpeningManagerSetupWindow)
        #expect(log.lines.isEmpty)
    }

    @MainActor
    @Test func startDuringOpenDiscardsLateCodeAndLog() async {
        let transport = SetupWindowTransport(holdFirst: true)
        let model = makeSetupWindowModel(transport: transport)
        let log = SetupWindowLog()
        model.managerSetupLog = { line in log.append(line) }
        await model.start()
        let opening = Task { await model.openManagerSetupWindow() }
        await transport.waitUntilFirstHeld()
        #expect(model.isOpeningManagerSetupWindow)

        await model.start()
        await transport.releaseFirst()
        await opening.value

        #expect(model.managerSetupWindow == nil)
        #expect(!model.isOpeningManagerSetupWindow)
        #expect(log.lines.isEmpty)
    }

    @MainActor
    @Test func newestOverlappingOpenWins() async {
        let transport = SetupWindowTransport(holdFirst: true)
        let model = makeSetupWindowModel(transport: transport)
        await model.start()
        let first = Task { await model.openManagerSetupWindow() }
        await transport.waitUntilFirstHeld()
        #expect(model.isOpeningManagerSetupWindow)
        await model.openManagerSetupWindow()
        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("NEW2-7QPM")))
        await transport.releaseFirst()
        await first.value
        #expect(model.managerSetupWindow == .opened(ManagerSetupWindowCode("NEW2-7QPM")))
        #expect(!model.isOpeningManagerSetupWindow)
    }

    @Test func presentationStringsAndOutcomeMapping() {
        #expect(CommunityManagerSetupWindowPresentation.sectionTitle == "moot-mgr setup")
        #expect(CommunityManagerSetupWindowPresentation.explanation == "Open a one-time setup window to set or reset moot-mgr's password. Type the code shown here into moot-mgr when it first connects.")
        #expect(CommunityManagerSetupWindowPresentation.actionTitle == "Open Setup Window")
        #expect(CommunityManagerSetupWindowPresentation.opening == "Opening a setup window…")
        #expect(CommunityManagerSetupWindowPresentation.codeLabel == "Setup code")
        #expect(CommunityManagerSetupWindowPresentation.codeInstructions == "Type this code into moot-mgr. It works once and expires soon.")
        #expect(CommunityManagerSetupWindowPresentation.refused == "The daemon declined to open a setup window.")
        #expect(CommunityManagerSetupWindowPresentation.unavailable == "The daemon could not be reached, so no setup code was received. Make sure the daemon is running, then try again.")
        #expect(CommunityManagerSetupWindowPresentation.dismiss == "Done")
        #expect(CommunityManagerSetupWindowPresentation.statusText(.opened(ManagerSetupWindowCode("K7Q2-9XPM"))) == nil)
        for refusal: ManagerSetupWindowRefusal in [.rpcError(code: -32601), .malformedResult] {
            #expect(CommunityManagerSetupWindowPresentation.statusText(.refused(refusal)) == "The daemon declined to open a setup window.")
        }
        for failure: ManagerSetupWindowUnavailability in [.noConnection, .unanswered, .internalError] {
            #expect(CommunityManagerSetupWindowPresentation.statusText(.daemonUnavailable(failure)) == "The daemon could not be reached, so no setup code was received. Make sure the daemon is running, then try again.")
        }
    }
}
