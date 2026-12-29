import Foundation
import Testing

/// The unload at the end of `mootai serve` (`MootAICommand` in
/// `Sources/MootAIProgram`), checked in its source text. The command sits
/// behind `canImport(CoreAI)`, so this target reads the file by path.
///
/// The guard fails when the loop's end reverts to the unbounded `unloadAll()`,
/// or when the bound leaves the 3 s that sits inside the parent's 5 s graceful
/// exit: ModelRuntimeKit's MootAIChild stops this process after stdin EOF with
/// that exit before SIGKILL.
@Suite("mootai serve unloads within the parent's graceful exit")
struct MootAIServeUnloadBoundTests {
    /// The text of `Sources/MootAIProgram/MootAICommand.swift`. `#filePath` is
    /// `apps/mootx01/Tests/<target>/<file>`, so three levels up is `apps/mootx01`.
    private static func commandSource() throws -> String {
        let package = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        return try String(contentsOf: package.appendingPathComponent("Sources/MootAIProgram/MootAICommand.swift"),
                          encoding: .utf8)
    }

    /// The text of `static func serve(` through the brace that closes it. That
    /// brace is the first `\n    }\n`: nested blocks sit at deeper indent and
    /// cannot match it.
    private static func serveBody(_ source: String) throws -> Substring {
        let start = try #require(source.range(of: "static func serve("))
        let end = try #require(source.range(of: "\n    }\n", range: start.upperBound..<source.endIndex))
        return source[start.lowerBound..<end.upperBound]
    }

    @Test func serveEndsWithTheBoundedUnloadAll() throws {
        let body = try Self.serveBody(Self.commandSource())
        #expect(body.contains("unloadAll(within: Self.unloadBound)"))
        #expect(!body.contains("unloadAll()"))
    }

    /// The declared bound is exactly `.seconds(n)`, read from its declaration, and
    /// n is below the parent's 5 s exit.
    @Test func unloadBoundIsThreeSecondsInsideTheParentsFive() throws {
        let source = try Self.commandSource()
        let declaration = try #require(source.range(of: "static let unloadBound: Duration = .seconds("))
        let seconds = try #require(Int(source[declaration.upperBound...].prefix(while: { $0.isNumber })))
        #expect(seconds == 3)
        #expect(seconds < 5)
    }
}
